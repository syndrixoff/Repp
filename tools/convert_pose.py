"""MediaPipe pose models (.tflite, NHWC, fp16 and sparse weights) -> small ONNX files (NCHW, fp16 weights) for the Rust app.

Only what the app reads is kept: boxes and scores of the detector; landmarks, presence and world landmarks of the
landmark model. The segmentation and heat map branches fall away.
usage: python convert_pose.py <folder with the two .tflite files> <out folder>
needs: ai-edge-litert numpy onnx tflite
"""
import sys
import numpy as np, onnx, tflite
from onnx import helper as H, numpy_helper as NH, TensorProto as TP
from ai_edge_litert.interpreter import Interpreter, OpResolverType

src, dst = sys.argv[1:3]
NAMES = {v: k for k, v in vars(tflite.BuiltinOperator).items() if isinstance(v, int)}


def convert(path, keep, out):
    buf = open(path, 'rb').read(); m = tflite.Model.GetRootAsModel(buf, 0); g = m.Subgraphs(0)
    # constants (dequantised, densified) come from the interpreter with nothing optimised away
    it = Interpreter(model_path=path, experimental_preserve_all_tensors=True, experimental_op_resolver_type=OpResolverType.BUILTIN_WITHOUT_DEFAULT_DELEGATES); it.allocate_tensors()
    d = it.get_input_details()[0]; it.set_tensor(d['index'], np.zeros(d['shape'], 'f4')); it.invoke()
    ten = lambda i: g.Tensors(i)
    shape = lambda i: [int(x) for x in ten(i).ShapeAsNumpy()] if ten(i).ShapeLength() else []
    const, ops = set(), []
    for i in range(g.TensorsLength()):
        if m.Buffers(ten(i).Buffer()).DataLength(): const.add(i)
    for i in range(g.OperatorsLength()):
        o = g.Operators(i); c = m.OperatorCodes(o.OpcodeIndex()); k = NAMES[max(c.BuiltinCode(), c.DeprecatedBuiltinCode())]
        if k in ('DEQUANTIZE', 'DENSIFY') and o.Inputs(0) in const: const.add(o.Outputs(0))
        else: ops.append((k, o))
    outs = {ten(g.Outputs(i)).Name().decode(): g.Outputs(i) for i in range(g.OutputsLength())}
    need = {outs[k] for k in keep}; used = []
    for k, o in reversed(ops):
        if o.Outputs(0) in need:
            used.append((k, o)); need |= {o.Inputs(j) for j in range(o.InputsLength()) if o.Inputs(j) >= 0 and o.Inputs(j) not in const}
    nodes, init, cache = [], [], {}
    T = lambda i: f't{i}'

    def weight(a, name):
        a = np.ascontiguousarray(a)
        init.append(NH.from_array(a.astype('f2'), name + '_h')); nodes.append(H.make_node('Cast', [name + '_h'], [name], to=TP.FLOAT)); return name

    def ints(v, name): init.append(NH.from_array(np.array(v, 'i8'), name)); return name

    def opt(o, cls):
        x = cls(); t = o.BuiltinOptions(); x.Init(t.Bytes, t.Pos); return x

    def act(a, o, n):
        y = T(o.Outputs(0))
        if a == tflite.ActivationFunctionType.NONE: return y
        z = y + '_raw'
        if a == tflite.ActivationFunctionType.RELU: post.append(H.make_node('Relu', [z], [y]))
        elif a == tflite.ActivationFunctionType.RELU6:
            init.append(NH.from_array(np.float32(0), f'lo{n}')); init.append(NH.from_array(np.float32(6), f'hi{n}')); post.append(H.make_node('Clip', [z, f'lo{n}', f'hi{n}'], [y]))
        else: raise ValueError(a)
        return z

    def same(i, k, s):
        p = []
        for x, kk, ss in zip(i, k, s): t = max((-(-x // ss) - 1) * ss + kk - x, 0); p.append((t // 2, t - t // 2))
        return [p[0][0], p[1][0], p[0][1], p[1][1]]

    for n, (k, o) in enumerate(reversed(used)):
        post = []; I = [o.Inputs(j) for j in range(o.InputsLength())]; s0 = shape(I[0])
        if k in ('CONV_2D', 'DEPTHWISE_CONV_2D'):
            x = opt(o, tflite.Conv2DOptions if k == 'CONV_2D' else tflite.DepthwiseConv2DOptions); w = it.get_tensor(I[1]); st = [x.StrideH(), x.StrideW()]; ks = list(w.shape[1:3])
            assert x.DilationHFactor() == x.DilationWFactor() == 1
            pads = same(s0[1:3], ks, st) if x.Padding() == tflite.Padding.SAME else [0] * 4
            w = w.transpose(0, 3, 1, 2) if k == 'CONV_2D' else w.transpose(3, 0, 1, 2)
            ins = [T(I[0]), weight(w, f'w{n}')] + ([weight(it.get_tensor(I[2]), f'b{n}')] if len(I) > 2 and I[2] >= 0 else [])
            nodes.append(H.make_node('Conv', ins, [act(x.FusedActivationFunction(), o, n)], kernel_shape=ks, strides=st, pads=pads, group=1 if k == 'CONV_2D' else s0[3]))
        elif k == 'ADD': nodes.append(H.make_node('Add', [T(I[0]), T(I[1])], [act(opt(o, tflite.AddOptions).FusedActivationFunction(), o, n)]))
        elif k == 'PAD':
            p = it.get_tensor(I[1])[[0, 3, 1, 2]]; nodes.append(H.make_node('Pad', [T(I[0]), ints(p.T.ravel(), f'p{n}')], [T(o.Outputs(0))]))
        elif k == 'MAX_POOL_2D':
            x = opt(o, tflite.Pool2DOptions); ks, st = [x.FilterHeight(), x.FilterWidth()], [x.StrideH(), x.StrideW()]
            nodes.append(H.make_node('MaxPool', [T(I[0])], [act(x.FusedActivationFunction(), o, n)], kernel_shape=ks, strides=st, pads=same(s0[1:3], ks, st) if x.Padding() == 0 else [0] * 4))
        elif k == 'RESIZE_BILINEAR':
            x = opt(o, tflite.ResizeBilinearOptions); h, w = shape(o.Outputs(0))[1:3]; r = h // s0[1]
            assert r == 2 and w == 2 * s0[2], (s0, h, w)
            mode = 'align_corners' if x.AlignCorners() else 'half_pixel' if x.HalfPixelCenters() else 'asymmetric'; print('resize', mode)
            init.append(NH.from_array(np.array([1, 1, 2, 2], 'f4'), f's{n}')); nodes.append(H.make_node('Resize', [T(I[0]), '', f's{n}'], [T(o.Outputs(0))], mode='linear', coordinate_transformation_mode=mode))
        elif k == 'DEPTH_TO_SPACE': nodes.append(H.make_node('DepthToSpace', [T(I[0])], [T(o.Outputs(0))], blocksize=opt(o, tflite.DepthToSpaceOptions).BlockSize(), mode='DCR'))
        elif k == 'LOGISTIC': nodes.append(H.make_node('Sigmoid', [T(I[0])], [T(o.Outputs(0))]))
        elif k == 'RESHAPE':
            y = T(I[0])
            if len(s0) == 4: nodes.append(H.make_node('Transpose', [y], [f'nhwc{n}'], perm=[0, 2, 3, 1])); y = f'nhwc{n}'
            nodes.append(H.make_node('Reshape', [y, ints(shape(o.Outputs(0)), f'r{n}')], [T(o.Outputs(0))]))
        elif k == 'CONCATENATION':
            ax = opt(o, tflite.ConcatenationOptions).Axis(); ax = ax % len(s0); ax = {0: 0, 1: 2, 2: 3, 3: 1}[ax] if len(s0) == 4 else ax
            nodes.append(H.make_node('Concat', [T(i) for i in I], [T(o.Outputs(0))], axis=ax))
        else: raise ValueError(k)
        nodes += post
    gi = g.Inputs(0); si = shape(gi)
    final = [H.make_tensor_value_info(T(outs[k]), TP.FLOAT, shape(outs[k])) for k in keep]
    gr = H.make_graph(nodes, 'pose', [H.make_tensor_value_info(T(gi), TP.FLOAT, [1, si[3], si[1], si[2]])], final, init)
    mo = H.make_model(gr, opset_imports=[H.make_opsetid('', 13)]); mo.ir_version = 8; onnx.checker.check_model(mo); onnx.save(mo, out)
    # compare with the original
    import onnxruntime as ort
    x = np.random.default_rng(1).random(si).astype('f4'); it.set_tensor(d['index'], x); it.invoke()
    r = ort.InferenceSession(out, providers=['CPUExecutionProvider']).run(None, {T(gi): x.transpose(0, 3, 1, 2)})
    for k, a in zip(keep, r):
        b = it.get_tensor(outs[k]); print(out, k, a.shape, 'largest difference', float(np.abs(a.reshape(b.shape) - b).max()), 'of', float(np.abs(b).max()))
    print(len(used), 'of', len(ops), 'operations kept')


convert(src + '/pose_detector.tflite', ['Identity', 'Identity_1'], dst + '/pose_detect.onnx')
convert(src + '/pose_landmarks_detector.tflite', ['Identity', 'Identity_1', 'Identity_4'], dst + '/pose_marks.onnx')
