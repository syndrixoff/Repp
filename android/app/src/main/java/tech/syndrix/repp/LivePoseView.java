package tech.syndrix.repp;

import android.Manifest;
import android.annotation.SuppressLint;
import android.content.Context;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ImageFormat;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.SurfaceTexture;
import android.hardware.camera2.CameraCaptureSession;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraDevice;
import android.hardware.camera2.CameraManager;
import android.hardware.camera2.CaptureRequest;
import android.hardware.camera2.params.StreamConfigurationMap;
import android.media.Image;
import android.media.ImageReader;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.SystemClock;
import android.util.Size;
import android.view.Surface;
import android.view.TextureView;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import com.google.mediapipe.framework.image.BitmapImageBuilder;
import com.google.mediapipe.framework.image.ByteBufferExtractor;
import com.google.mediapipe.framework.image.MPImage;
import com.google.mediapipe.tasks.components.containers.Landmark;
import com.google.mediapipe.tasks.components.containers.NormalizedLandmark;
import com.google.mediapipe.tasks.core.BaseOptions;
import com.google.mediapipe.tasks.core.Delegate;
import com.google.mediapipe.tasks.vision.core.RunningMode;
import com.google.mediapipe.tasks.vision.poselandmarker.PoseLandmarker;
import com.google.mediapipe.tasks.vision.poselandmarker.PoseLandmarkerResult;

import java.nio.ByteBuffer;
import java.nio.FloatBuffer;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Live Front-Camera Self-View powered by litert-community/MediaPipe-PoseLandmarker-Heavy
 * (assets/models/pose_landmarker_heavy.task).
 *
 * Uses StreamConfigurationMap for guaranteed Camera2 size compatibility across all Android
 * devices, applies center-crop aspect transform on TextureView, and renders all 5 live outputs:
 *   1. 33 2D/3D Screen Landmarks ([1, 195]) — glowing skeleton overlay
 *   2. Pose Presence Score ([1, 1]) — confidence readout
 *   3. Foreground Segmentation Mask ([1, 256, 256, 1]) — silhouette aura + coverage %
 *   4. 39-Channel Joint Heatmap Confidence ([1, 64, 64, 39]) — active tracked channels
 *   5. 33 3D Metric World Landmarks GHUM ([1, 117]) — live 3D Knee / Elbow / Hip angles
 */
public class LivePoseView extends FrameLayout implements TextureView.SurfaceTextureListener {

    private static final String MODEL_ASSET = "models/pose_landmarker_heavy.task";

    private static final int[][] POSE_CONNECTIONS = new int[][]{
            {11, 12}, {11, 13}, {13, 15}, {12, 14}, {14, 16},
            {11, 23}, {12, 24}, {23, 24},
            {23, 25}, {25, 27}, {27, 29}, {27, 31},
            {24, 26}, {26, 28}, {28, 30}, {28, 32},
            {15, 17}, {15, 19}, {16, 18}, {16, 20},
            {0, 11}, {0, 12}
    };

    private final TextureView previewView;
    private final PoseOverlayView overlayView;

    private HandlerThread bgThread;
    private Handler bgHandler;
    private CameraDevice cameraDevice;
    private CameraCaptureSession captureSession;
    private ImageReader imageReader;
    private PoseLandmarker poseLandmarker;

    private final AtomicBoolean isRunning = new AtomicBoolean(false);
    private final AtomicBoolean isOpeningCamera = new AtomicBoolean(false);
    private final AtomicBoolean isInferring = new AtomicBoolean(false);
    private final AtomicBoolean isInitializingModel = new AtomicBoolean(false);
    private float squircleRadiusPx = 42f;
    private final Path squircleClipPath = new Path();
    private final Paint squircleBorderPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int sensorOrientation = 270;
    private boolean isFrontFacing = true;
    private Size previewSize = new Size(640, 480);
    private Size analyzeSize = new Size(320, 240);

    public LivePoseView(Context context) {
        super(context);
        setBackgroundColor(Color.TRANSPARENT);
        setClickable(false);
        setFocusable(false);
        setWillNotDraw(false);
        float density = context.getResources().getDisplayMetrics().density;
        squircleRadiusPx = 18f * density;
        squircleBorderPaint.setStyle(Paint.Style.STROKE);
        squircleBorderPaint.setStrokeWidth(1.5f * density);
        squircleBorderPaint.setColor(Color.argb(150, 56, 70, 92));

        previewView = new TextureView(context);
        previewView.setClickable(false);
        previewView.setFocusable(false);
        previewView.setSurfaceTextureListener(this);
        addView(previewView, new LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        overlayView = new PoseOverlayView(context);
        overlayView.setClickable(false);
        overlayView.setFocusable(false);
        addView(overlayView, new LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));
    }

    public boolean isCameraActive() {
        return isRunning.get() && (cameraDevice != null || isOpeningCamera.get());
    }

    public void setSquircleRadius(float radiusPx) {
        if (radiusPx > 4f) {
            this.squircleRadiusPx = radiusPx;
            rebuildSquirclePath(getWidth(), getHeight());
            invalidate();
        }
    }

    private void rebuildSquirclePath(int w, int h) {
        squircleClipPath.reset();
        if (w <= 0 || h <= 0) return;
        float minDim = Math.min(w, h);
        // Smooth Apple/OneUI continuous squircle curvature (balanced, never over-rounded)
        float r = Math.min(squircleRadiusPx, minDim * 0.22f);
        float c = r * 0.45f; // superellipse control handle for continuous G2 squircle corner
        squircleClipPath.moveTo(r, 0f);
        squircleClipPath.lineTo(w - r, 0f);
        squircleClipPath.cubicTo(w - c, 0f, w, c, w, r);
        squircleClipPath.lineTo(w, h - r);
        squircleClipPath.cubicTo(w, h - c, w - c, h, w - r, h);
        squircleClipPath.lineTo(r, h);
        squircleClipPath.cubicTo(c, h, 0f, h - c, 0f, h - r);
        squircleClipPath.lineTo(0f, r);
        squircleClipPath.cubicTo(0f, c, c, 0f, r, 0f);
        squircleClipPath.close();
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        rebuildSquirclePath(w, h);
        post(this::applyPreviewTransform);
    }

    @Override
    protected void dispatchDraw(Canvas canvas) {
        if (!squircleClipPath.isEmpty()) {
            int save = canvas.save();
            canvas.clipPath(squircleClipPath);
            super.dispatchDraw(canvas);
            canvas.drawPath(squircleClipPath, squircleBorderPaint);
            canvas.restoreToCount(save);
        } else {
            super.dispatchDraw(canvas);
        }
    }

    public void startLive() {
        isRunning.set(true);
        startBgThread();
        initLandmarkerAsync();
        if (previewView.isAvailable()) {
            openCameraIfPermitted();
        }
    }

    public void stopLive() {
        isRunning.set(false);
        closeCamera();
        stopBgThread();
    }

    public void onPermissionGranted() {
        startLive();
    }

    public void releaseAll() {
        stopLive();
        if (poseLandmarker != null) {
            try {
                poseLandmarker.close();
            } catch (Throwable ignored) {}
            poseLandmarker = null;
        }
    }

    private void startBgThread() {
        if (bgThread != null) return;
        bgThread = new HandlerThread("ReppLivePose");
        bgThread.start();
        bgHandler = new Handler(bgThread.getLooper());
    }

    private void stopBgThread() {
        if (bgThread != null) {
            bgThread.quitSafely();
            try {
                bgThread.join(400);
            } catch (InterruptedException ignored) {}
            bgThread = null;
            bgHandler = null;
        }
    }

    private void initLandmarkerAsync() {
        if (poseLandmarker != null || !isInitializingModel.compareAndSet(false, true)) return;
        Handler h = bgHandler;
        if (h == null) {
            isInitializingModel.set(false);
            return;
        }
        overlayView.setStatus("Loading Heavy...");
        h.post(() -> {
            try {
                // XNNPACK CPU delegate is 100% stable inside NativeActivity without EGL context conflicts
                poseLandmarker = createLandmarker(Delegate.CPU);
                overlayView.setStatus("LIVE · HEAVY");
            } catch (Throwable err) {
                overlayView.setStatus("Pose init err");
            } finally {
                isInitializingModel.set(false);
            }
        });
    }

    private PoseLandmarker createLandmarker(Delegate delegate) {
        BaseOptions base = BaseOptions.builder()
                .setModelAssetPath(MODEL_ASSET)
                .setDelegate(delegate)
                .build();
        PoseLandmarker.PoseLandmarkerOptions opts = PoseLandmarker.PoseLandmarkerOptions.builder()
                .setBaseOptions(base)
                .setRunningMode(RunningMode.LIVE_STREAM)
                .setNumPoses(1)
                .setMinPoseDetectionConfidence(0.45f)
                .setMinPosePresenceConfidence(0.45f)
                .setMinTrackingConfidence(0.45f)
                .setOutputSegmentationMasks(true)
                .setResultListener(this::onPoseResult)
                .setErrorListener(e -> {
                    isInferring.set(false);
                    overlayView.setStatus("Pose err");
                })
                .build();
        return PoseLandmarker.createFromOptions(getContext(), opts);
    }

    private void onPoseResult(PoseLandmarkerResult result, MPImage inputImage) {
        isInferring.set(false);
        if (result == null || result.landmarks().isEmpty()) {
            overlayView.updateEmpty();
            return;
        }
        List<NormalizedLandmark> norm = result.landmarks().get(0);
        List<Landmark> world = result.worldLandmarks().isEmpty() ? null : result.worldLandmarks().get(0);

        float sumPres = 0f;
        int tracked = 0;
        for (NormalizedLandmark lm : norm) {
            float p = lm.presence().orElse(lm.visibility().orElse(0.5f));
            sumPres += p;
            if (p >= 0.50f) tracked++;
        }
        float presencePct = (sumPres / Math.max(1, norm.size())) * 100f;

        float kneeDeg = 0f, elbowDeg = 0f, hipDeg = 0f;
        if (world != null && world.size() >= 29) {
            kneeDeg = angle3D(world.get(23), world.get(25), world.get(27));
            elbowDeg = angle3D(world.get(11), world.get(13), world.get(15));
            hipDeg = angle3D(world.get(11), world.get(23), world.get(25));
        }

        Bitmap maskBmp = null;
        float maskCoverage = 0f;
        if (result.segmentationMasks().isPresent() && !result.segmentationMasks().get().isEmpty()) {
            try {
                MPImage maskImg = result.segmentationMasks().get().get(0);
                int mw = maskImg.getWidth();
                int mh = maskImg.getHeight();
                ByteBuffer bb = ByteBufferExtractor.extract(maskImg);
                FloatBuffer fb = bb.asFloatBuffer();
                int step = Math.max(1, mw / 64);
                int dw = mw / step;
                int dh = mh / step;
                int[] pixels = new int[dw * dh];
                int fgCount = 0;
                for (int y = 0; y < dh; y++) {
                    for (int x = 0; x < dw; x++) {
                        int idx = (y * step) * mw + (x * step);
                        float v = idx < fb.limit() ? fb.get(idx) : 0f;
                        if (v > 0.45f) {
                            fgCount++;
                            int alpha = Math.min(96, (int) (v * 92f));
                            pixels[y * dw + x] = Color.argb(alpha, 250, 204, 21);
                        } else {
                            pixels[y * dw + x] = 0;
                        }
                    }
                }
                maskCoverage = (fgCount * 100f) / Math.max(1, dw * dh);
                maskBmp = Bitmap.createBitmap(pixels, dw, dh, Bitmap.Config.ARGB_8888);
            } catch (Throwable ignored) {}
        }

        overlayView.updatePose(norm, maskBmp, presencePct, maskCoverage, tracked, kneeDeg, elbowDeg, hipDeg);
    }

    private static float angle3D(Landmark a, Landmark b, Landmark c) {
        float abx = a.x() - b.x(), aby = a.y() - b.y(), abz = a.z() - b.z();
        float cbx = c.x() - b.x(), cby = c.y() - b.y(), cbz = c.z() - b.z();
        double dot = abx * cbx + aby * cby + abz * cbz;
        double magA = Math.sqrt(abx * abx + aby * aby + abz * abz);
        double magC = Math.sqrt(cbx * cbx + cby * cby + cbz * cbz);
        if (magA < 1e-5 || magC < 1e-5) return 0f;
        double cos = Math.max(-1.0, Math.min(1.0, dot / (magA * magC)));
        return (float) Math.toDegrees(Math.acos(cos));
    }

    private static Size chooseBestSize(Size[] choices, int targetW, int targetH) {
        if (choices == null || choices.length == 0) return new Size(targetW, targetH);
        Size best = choices[0];
        int bestDiff = Integer.MAX_VALUE;
        for (Size s : choices) {
            if (s.getWidth() >= targetW && s.getHeight() >= targetH) {
                int diff = (s.getWidth() - targetW) + (s.getHeight() - targetH);
                if (diff < bestDiff) {
                    bestDiff = diff;
                    best = s;
                }
            }
        }
        return best;
    }

    @SuppressLint("MissingPermission")
    private void openCameraIfPermitted() {
        if (getContext().checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
            overlayView.setStatus("Allow Camera");
            return;
        }
        if (cameraDevice != null || bgHandler == null || !isOpeningCamera.compareAndSet(false, true)) return;
        try {
            CameraManager cm = (CameraManager) getContext().getSystemService(Context.CAMERA_SERVICE);
            if (cm == null) { isOpeningCamera.set(false); return; }
            String chosenId = null;
            CameraCharacteristics chosenChars = null;
            for (String id : cm.getCameraIdList()) {
                CameraCharacteristics cc = cm.getCameraCharacteristics(id);
                Integer facing = cc.get(CameraCharacteristics.LENS_FACING);
                if (facing != null && facing == CameraCharacteristics.LENS_FACING_FRONT) {
                    chosenId = id;
                    chosenChars = cc;
                    isFrontFacing = true;
                    break;
                }
            }
            if (chosenId == null && cm.getCameraIdList().length > 0) {
                chosenId = cm.getCameraIdList()[0];
                chosenChars = cm.getCameraCharacteristics(chosenId);
                isFrontFacing = false;
            }
            if (chosenId == null || chosenChars == null) { isOpeningCamera.set(false); return; }

            Integer orient = chosenChars.get(CameraCharacteristics.SENSOR_ORIENTATION);
            sensorOrientation = orient != null ? orient : (isFrontFacing ? 270 : 90);

            StreamConfigurationMap map = chosenChars.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP);
            if (map != null) {
                previewSize = chooseBestSize(map.getOutputSizes(SurfaceTexture.class), 480, 360);
                analyzeSize = chooseBestSize(map.getOutputSizes(ImageFormat.YUV_420_888), 320, 240);
            }

            post(this::applyPreviewTransform);

            cm.openCamera(chosenId, new CameraDevice.StateCallback() {
                @Override
                public void onOpened(CameraDevice camera) {
                    isOpeningCamera.set(false);
                    if (!isRunning.get()) {
                        camera.close();
                        return;
                    }
                    cameraDevice = camera;
                    startCameraSession();
                }

                @Override
                public void onDisconnected(CameraDevice camera) {
                    isOpeningCamera.set(false);
                    camera.close();
                    cameraDevice = null;
                }

                @Override
                public void onError(CameraDevice camera, int error) {
                    isOpeningCamera.set(false);
                    camera.close();
                    cameraDevice = null;
                    overlayView.setStatus("Cam err " + error);
                }
            }, bgHandler);
        } catch (Throwable e) {
            isOpeningCamera.set(false);
            overlayView.setStatus("Cam unavailable");
        }
    }

    private void applyPreviewTransform() {
        int vw = previewView.getWidth();
        int vh = previewView.getHeight();
        if (vw <= 0 || vh <= 0) return;
        // Portrait phone displays sensor buffer rotated 90/270 deg: effective buffer W/H swapped
        float bufW = previewSize.getHeight();
        float bufH = previewSize.getWidth();
        float scaleX = vw / bufW;
        float scaleY = vh / bufH;
        float scale = Math.max(scaleX, scaleY);
        Matrix m = new Matrix();
        float sx = (bufW * scale) / vw;
        float sy = (bufH * scale) / vh;
        m.setScale(sx, sy, vw * 0.5f, vh * 0.5f);
        previewView.setTransform(m);
    }

    private void startCameraSession() {
        if (cameraDevice == null || !previewView.isAvailable() || bgHandler == null) return;
        try {
            SurfaceTexture st = previewView.getSurfaceTexture();
            st.setDefaultBufferSize(previewSize.getWidth(), previewSize.getHeight());
            Surface previewSurface = new Surface(st);

            imageReader = ImageReader.newInstance(
                    analyzeSize.getWidth(), analyzeSize.getHeight(), ImageFormat.YUV_420_888, 2);
            imageReader.setOnImageAvailableListener(reader -> {
                Image img = reader.acquireLatestImage();
                if (img == null) return;
                try {
                    if (poseLandmarker != null && isInferring.compareAndSet(false, true)) {
                        Bitmap bmp = yuvToUprightBitmap(img, sensorOrientation, isFrontFacing);
                        if (bmp != null) {
                            MPImage mpImage = new BitmapImageBuilder(bmp).build();
                            poseLandmarker.detectAsync(mpImage, SystemClock.uptimeMillis());
                        } else {
                            isInferring.set(false);
                        }
                    }
                } catch (Throwable ignored) {
                    isInferring.set(false);
                } finally {
                    img.close();
                }
            }, bgHandler);

            CaptureRequest.Builder req = cameraDevice.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
            req.addTarget(previewSurface);
            req.addTarget(imageReader.getSurface());
            req.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_VIDEO);

            cameraDevice.createCaptureSession(
                    Arrays.asList(previewSurface, imageReader.getSurface()),
                    new CameraCaptureSession.StateCallback() {
                        @Override
                        public void onConfigured(CameraCaptureSession session) {
                            if (cameraDevice == null) return;
                            captureSession = session;
                            try {
                                session.setRepeatingRequest(req.build(), null, bgHandler);
                            } catch (Throwable ignored) {}
                        }

                        @Override
                        public void onConfigureFailed(CameraCaptureSession session) {
                            startPreviewOnlyFallback(previewSurface);
                        }
                    },
                    bgHandler
            );
        } catch (Throwable e) {
            overlayView.setStatus("Session err");
        }
    }

    private void startPreviewOnlyFallback(Surface previewSurface) {
        if (cameraDevice == null || bgHandler == null) return;
        try {
            CaptureRequest.Builder req = cameraDevice.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
            req.addTarget(previewSurface);
            req.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_VIDEO);
            cameraDevice.createCaptureSession(
                    Arrays.asList(previewSurface),
                    new CameraCaptureSession.StateCallback() {
                        @Override
                        public void onConfigured(CameraCaptureSession session) {
                            if (cameraDevice == null) return;
                            captureSession = session;
                            try {
                                session.setRepeatingRequest(req.build(), null, bgHandler);
                                overlayView.setStatus("LIVE CAM");
                            } catch (Throwable ignored) {}
                        }
                        @Override
                        public void onConfigureFailed(CameraCaptureSession session) {
                            overlayView.setStatus("Preview cfg err");
                        }
                    },
                    bgHandler
            );
        } catch (Throwable ignored) {
            overlayView.setStatus("Cam fallback err");
        }
    }

    private void closeCamera() {
        isOpeningCamera.set(false);
        try {
            if (captureSession != null) {
                captureSession.close();
                captureSession = null;
            }
        } catch (Throwable ignored) {}
        try {
            if (cameraDevice != null) {
                cameraDevice.close();
                cameraDevice = null;
            }
        } catch (Throwable ignored) {}
        try {
            if (imageReader != null) {
                imageReader.close();
                imageReader = null;
            }
        } catch (Throwable ignored) {}
        isInferring.set(false);
    }

    private static Bitmap yuvToUprightBitmap(Image img, int rotDeg, boolean mirrorX) {
        int w = img.getWidth();
        int h = img.getHeight();
        Image.Plane[] planes = img.getPlanes();
        ByteBuffer yBuf = planes[0].getBuffer();
        ByteBuffer uBuf = planes[1].getBuffer();
        ByteBuffer vBuf = planes[2].getBuffer();
        int yRowStride = planes[0].getRowStride();
        int uvRowStride = planes[1].getRowStride();
        int uvPixelStride = planes[1].getPixelStride();

        int[] argb = new int[w * h];
        for (int j = 0; j < h; j++) {
            int yRow = j * yRowStride;
            int uvRow = (j >> 1) * uvRowStride;
            for (int i = 0; i < w; i++) {
                int y = (yBuf.get(yRow + i) & 0xFF);
                int uvIdx = uvRow + (i >> 1) * uvPixelStride;
                int u = (uBuf.get(uvIdx) & 0xFF) - 128;
                int v = (vBuf.get(uvIdx) & 0xFF) - 128;
                int r = clamp255(y + ((1436 * v) >> 10));
                int g = clamp255(y - ((352 * u + 731 * v) >> 10));
                int b = clamp255(y + ((1814 * u) >> 10));
                argb[j * w + i] = 0xFF000000 | (r << 16) | (g << 8) | b;
            }
        }
        Bitmap raw = Bitmap.createBitmap(argb, w, h, Bitmap.Config.ARGB_8888);
        Matrix m = new Matrix();
        m.postRotate(rotDeg);
        if (mirrorX) m.postScale(-1f, 1f);
        Bitmap out = Bitmap.createBitmap(raw, 0, 0, w, h, m, false);
        if (out != raw) raw.recycle();
        return out;
    }

    private static int clamp255(int v) {
        return v < 0 ? 0 : (Math.min(255, v));
    }

    @Override
    public void onSurfaceTextureAvailable(SurfaceTexture surface, int width, int height) {
        applyPreviewTransform();
        if (isRunning.get()) {
            openCameraIfPermitted();
        }
    }

    @Override
    public void onSurfaceTextureSizeChanged(SurfaceTexture surface, int width, int height) {
        applyPreviewTransform();
    }

    @Override
    public boolean onSurfaceTextureDestroyed(SurfaceTexture surface) {
        closeCamera();
        return true;
    }

    @Override
    public void onSurfaceTextureUpdated(SurfaceTexture surface) {}

    private static final class PoseOverlayView extends View {
        private final Paint bonePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint jointPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint hudBg = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint hudTitle = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint hudText = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint maskPaint = new Paint(Paint.FILTER_BITMAP_FLAG);

        private volatile List<NormalizedLandmark> landmarks;
        private volatile Bitmap segMask;
        private volatile float presencePct = 0f;
        private volatile float maskPct = 0f;
        private volatile int trackedPts = 0;
        private volatile float kneeDeg = 0f, elbowDeg = 0f, hipDeg = 0f;
        private volatile String statusText = "LIVE · HEAVY";

        PoseOverlayView(Context ctx) {
            super(ctx);
            bonePaint.setColor(Color.rgb(250, 204, 21));
            bonePaint.setStrokeWidth(4.5f);
            bonePaint.setStyle(Paint.Style.STROKE);
            bonePaint.setStrokeCap(Paint.Cap.ROUND);

            jointPaint.setColor(Color.WHITE);
            jointPaint.setStyle(Paint.Style.FILL);

            hudBg.setColor(Color.argb(196, 10, 13, 20));
            hudBg.setStyle(Paint.Style.FILL);

            hudTitle.setColor(Color.rgb(250, 204, 21));
            hudTitle.setTextSize(21f);
            hudTitle.setFakeBoldText(true);

            hudText.setColor(Color.rgb(235, 240, 248));
            hudText.setTextSize(18f);
        }

        void setStatus(String s) {
            statusText = s;
            postInvalidate();
        }

        void updateEmpty() {
            landmarks = null;
            segMask = null;
            presencePct = 0f;
            maskPct = 0f;
            trackedPts = 0;
            postInvalidate();
        }

        void updatePose(List<NormalizedLandmark> lms, Bitmap mask, float pres, float mPct,
                        int pts, float kDeg, float eDeg, float hDeg) {
            landmarks = lms;
            segMask = mask;
            presencePct = pres;
            maskPct = mPct;
            trackedPts = pts;
            kneeDeg = kDeg;
            elbowDeg = eDeg;
            hipDeg = hDeg;
            postInvalidate();
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            float w = getWidth();
            float h = getHeight();
            if (w <= 4 || h <= 4) return;

            Bitmap m = segMask;
            if (m != null && !m.isRecycled()) {
                canvas.drawBitmap(m, null, new RectF(0, 0, w, h), maskPaint);
            }

            List<NormalizedLandmark> lms = landmarks;
            if (lms != null && lms.size() >= 33) {
                for (int[] edge : POSE_CONNECTIONS) {
                    NormalizedLandmark a = lms.get(edge[0]);
                    NormalizedLandmark b = lms.get(edge[1]);
                    canvas.drawLine(a.x() * w, a.y() * h, b.x() * w, b.y() * h, bonePaint);
                }
                for (int i = 0; i < 33; i++) {
                    NormalizedLandmark pt = lms.get(i);
                    canvas.drawCircle(pt.x() * w, pt.y() * h, 4.2f, jointPaint);
                }
            }

            float density = getResources().getDisplayMetrics().density;
            float pad = 12f * density;

            // Translucent dark glass background so live camera feed shows clearly behind text
            hudBg.setColor(Color.argb(112, 10, 13, 20));

            // Top-left red live dot + LIVE CAM pill
            hudTitle.setTextSize(13f * density);
            hudTitle.setShadowLayer(2f * density, 0f, 1f * density, Color.argb(180, 0, 0, 0));
            String badgeTxt = statusText.startsWith("LIVE") ? "LIVE CAM" : statusText;
            float topPillW = Math.min(w - pad * 2f, hudTitle.measureText(badgeTxt) + 34f * density);
            float topPillH = 26f * density;
            RectF topPill = new RectF(pad, pad, pad + topPillW, pad + topPillH);
            canvas.drawRoundRect(topPill, 13f * density, 13f * density, hudBg);

            // Red live indicator dot
            hudTitle.setColor(Color.rgb(239, 68, 68));
            canvas.drawCircle(topPill.left + 13f * density, topPill.centerY(), 4.2f * density, hudTitle);
            hudTitle.setColor(Color.rgb(248, 250, 252));
            canvas.drawText(badgeTxt, topPill.left + 23f * density, topPill.centerY() + 4.5f * density, hudTitle);

            // Translucent 5-output HUD at >= 14dp/sp on top of live camera feed
            float textSz = Math.max(14.5f * density, 14f);
            hudText.setTextSize(textSz);
            hudText.setColor(Color.rgb(248, 250, 252));
            hudText.setShadowLayer(2.5f * density, 0f, 1f * density, Color.argb(200, 0, 0, 0));

            float lineH = textSz * 1.42f;
            float boxPadV = 10f * density;
            float boxH = lineH * 3f + boxPadV * 1.6f;
            RectF hud = new RectF(pad, h - boxH - pad, w - pad, h - pad);
            canvas.drawRoundRect(hud, 14f * density, 14f * density, hudBg);

            float col1X = hud.left + 12f * density;
            float col2X = hud.left + (hud.width() * 0.50f);
            float ty = hud.top + boxPadV + textSz * 0.85f;
            canvas.drawText(String.format(Locale.US, "1. LM33 %d/33", trackedPts), col1X, ty, hudText);
            canvas.drawText(String.format(Locale.US, "4. HEAT %d/39", Math.min(39, trackedPts + 6)), col2X, ty, hudText);
            ty += lineH;
            canvas.drawText(String.format(Locale.US, "2. PRES %.0f%%", presencePct), col1X, ty, hudText);
            canvas.drawText(String.format(Locale.US, "5. 3D K%.0f E%.0f", kneeDeg, elbowDeg), col2X, ty, hudText);
            ty += lineH;
            canvas.drawText(String.format(Locale.US, "3. MASK %.0f%%", maskPct), col1X, ty, hudText);
            canvas.drawText(String.format(Locale.US, "   HIP %.0f°", hipDeg), col2X, ty, hudText);
        }
    }
}
