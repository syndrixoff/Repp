package tech.syndrix.repp;

import android.Manifest;
import android.app.NativeActivity;
import android.content.pm.PackageManager;
import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.graphics.Outline;
import android.graphics.PixelFormat;
import android.graphics.SurfaceTexture;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.os.Build;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.Surface;
import android.view.TextureView;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewOutlineProvider;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

public class MainActivity extends NativeActivity implements TextureView.SurfaceTextureListener {

    static {
        System.loadLibrary("repp_min");
    }

    private static native boolean nativeOnBackPressed();

    private FrameLayout videoHost;
    private TextureView textureView;
    private Surface videoSurface;
    private MediaPlayer mediaPlayer;

    private String currentAsset = null;
    private boolean desiredVisible = false;
    private boolean desiredPlaying = false;
    private float desiredSpeed = 1.0f;
    private float currentRadius = 28f;
    private int lastX = -1, lastY = -1, lastW = -1, lastH = -1;
    private OnBackInvokedCallback backCallback;
    private static final int REQ_CAMERA_PERM = 4041;
    private LivePoseView livePoseView;
    private WindowManager.LayoutParams poseWmParams;
    private boolean livePoseAttached = false;
    private boolean livePoseVisible = false;
    private boolean cameraPermRequested = false;
    private float livePoseRadius = 28f;
    private int lpX = -1, lpY = -1, lpW = -1, lpH = -1;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        configureStatusBar();
        setupBackNavigation();
        setupVideoOverlay();
    }

    private void setupBackNavigation() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            backCallback = () -> handleSystemBack();
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_OVERLAY, backCallback);
        }
    }

    private void handleSystemBack() {
        boolean consumed = false;
        try {
            consumed = nativeOnBackPressed();
        } catch (Throwable ignored) {
        }
        if (!consumed) {
            moveTaskToBack(true);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        handleSystemBack();
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() == KeyEvent.KEYCODE_BACK) {
            if (event.getAction() == KeyEvent.ACTION_UP && !event.isCanceled()) {
                handleSystemBack();
            }
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    private void setupVideoOverlay() {
        videoHost = new FrameLayout(this);
        videoHost.setClickable(false);
        videoHost.setFocusable(false);
        videoHost.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        textureView = new TextureView(this);
        textureView.setClickable(false);
        textureView.setFocusable(false);
        textureView.setVisibility(View.GONE);
        textureView.setSurfaceTextureListener(this);
        textureView.setClipToOutline(true);
        textureView.setOutlineProvider(new ViewOutlineProvider() {
            @Override
            public void getOutline(View view, Outline outline) {
                outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), currentRadius);
            }
        });

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(1, 1);
        lp.gravity = Gravity.TOP | Gravity.START;
        videoHost.addView(textureView, lp);

        livePoseView = new LivePoseView(this);
        livePoseView.setClipToOutline(true);
        livePoseView.setOutlineProvider(new ViewOutlineProvider() {
            @Override
            public void getOutline(View view, Outline outline) {
                outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), livePoseRadius);
            }
        });
        addContentView(videoHost, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));
    }

    // Called from Rust via JNI each frame when Min SDK's Scene reports a NativeMediaSlot
    public void updateNativeMedia(
            final boolean visible,
            final int x,
            final int y,
            final int w,
            final int h,
            final String assetPath,
            final boolean playing,
            final float speed,
            final float cornerRadius) {
        runOnUiThread(() -> {
            desiredVisible = visible && w > 8 && h > 8 && assetPath != null && !assetPath.isEmpty();
            desiredPlaying = playing;
            desiredSpeed = Math.max(0.25f, Math.min(2.0f, speed));

            if (!desiredVisible) {
                if (textureView != null && textureView.getVisibility() != View.GONE) {
                    textureView.setVisibility(View.GONE);
                }
                if (mediaPlayer != null) {
                    try {
                        if (mediaPlayer.isPlaying()) mediaPlayer.pause();
                    } catch (Throwable ignored) {}
                }
                return;
            }

            if (Math.abs(currentRadius - cornerRadius) > 1.0f) {
                currentRadius = cornerRadius;
                textureView.invalidateOutline();
            }

            if (x != lastX || y != lastY || w != lastW || h != lastH) {
                lastX = x; lastY = y; lastW = w; lastH = h;
                FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) textureView.getLayoutParams();
                lp.leftMargin = x;
                lp.topMargin = y;
                lp.width = w;
                lp.height = h;
                lp.gravity = Gravity.TOP | Gravity.START;
                textureView.setLayoutParams(lp);
            }

            if (textureView.getVisibility() != View.VISIBLE) {
                textureView.setVisibility(View.VISIBLE);
            }

            if (!assetPath.equals(currentAsset)) {
                currentAsset = assetPath;
                loadAndPlayAsset(assetPath);
            } else {
                syncPlaybackState();
            }
        });
    }

    private void detachLivePoseWindow() {
        if (livePoseAttached && livePoseView != null) {
            try {
                getWindowManager().removeViewImmediate(livePoseView);
            } catch (Throwable ignored) {}
            livePoseAttached = false;
        }
    }

    // Called from Rust via JNI when Timer Live-Pose column is active.
    // Uses a hardware-accelerated TYPE_APPLICATION_PANEL sub-window so it composites
    // directly above NativeActivity's ANativeWindow (DecorView children are suppressed by takeSurface).
    public void updateLivePose(
            final boolean visible,
            final int x,
            final int y,
            final int w,
            final int h,
            final float cornerRadius) {
        runOnUiThread(() -> {
            boolean show = visible && w > 8 && h > 8;
            boolean wasVisible = livePoseVisible;
            livePoseVisible = show;
            if (livePoseView == null) return;
            if (!show) {
                if (wasVisible || livePoseAttached) {
                    livePoseView.stopLive();
                    detachLivePoseWindow();
                }
                return;
            }
            if (Math.abs(livePoseRadius - cornerRadius) > 1.0f) {
                livePoseRadius = cornerRadius;
                livePoseView.setSquircleRadius(cornerRadius);
                livePoseView.invalidateOutline();
            }
            View decor = getWindow() != null ? getWindow().getDecorView() : null;
            if (decor == null || decor.getWindowToken() == null) {
                return;
            }
            if (!livePoseAttached) {
                lpX = x; lpY = y; lpW = w; lpH = h;
                poseWmParams = new WindowManager.LayoutParams(
                        w,
                        h,
                        x,
                        y,
                        WindowManager.LayoutParams.TYPE_APPLICATION_PANEL,
                        WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
                                | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
                                | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                                | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                                | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED,
                        PixelFormat.TRANSLUCENT
                );
                poseWmParams.gravity = Gravity.TOP | Gravity.START;
                poseWmParams.token = decor.getWindowToken();
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    poseWmParams.layoutInDisplayCutoutMode =
                            WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
                }
                try {
                    getWindowManager().addView(livePoseView, poseWmParams);
                    livePoseAttached = true;
                } catch (Throwable ignored) {
                    return;
                }
            } else if (x != lpX || y != lpY || w != lpW || h != lpH) {
                lpX = x; lpY = y; lpW = w; lpH = h;
                poseWmParams.x = x;
                poseWmParams.y = y;
                poseWmParams.width = w;
                poseWmParams.height = h;
                try {
                    getWindowManager().updateViewLayout(livePoseView, poseWmParams);
                } catch (Throwable ignored) {}
            }
            if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
                if (!cameraPermRequested) {
                    cameraPermRequested = true;
                    requestPermissions(new String[]{Manifest.permission.CAMERA}, REQ_CAMERA_PERM);
                }
                return;
            }
            if (!wasVisible || !livePoseView.isCameraActive()) {
                livePoseView.startLive();
            }
        });
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_CAMERA_PERM && grantResults.length > 0
                && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
            if (livePoseView != null && livePoseVisible) {
                livePoseView.onPermissionGranted();
            }
        }
    }

    private void loadAndPlayAsset(String assetPath) {
        releasePlayer();
        if (videoSurface == null) {
            return;
        }
        try {
            AssetFileDescriptor afd = getAssets().openFd(assetPath);
            MediaPlayer mp = new MediaPlayer();
            mp.setDataSource(afd.getFileDescriptor(), afd.getStartOffset(), afd.getLength());
            afd.close();
            mp.setSurface(videoSurface);
            mp.setLooping(true);
            mp.setVolume(0f, 0f);
            mp.setOnPreparedListener(player -> {
                mediaPlayer = player;
                syncPlaybackState();
            });
            mp.setOnErrorListener((player, what, extra) -> {
                if (textureView != null) textureView.setVisibility(View.GONE);
                return true;
            });
            mp.prepareAsync();
            mediaPlayer = mp;
        } catch (Throwable e) {
            // Asset doesn't have an MP4 video — hide TextureView cleanly so Min SDK's fallback frame shows
            currentAsset = null;
            if (textureView != null) {
                textureView.setVisibility(View.GONE);
            }
        }
    }

    private void syncPlaybackState() {
        if (mediaPlayer == null) return;
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                PlaybackParams params = mediaPlayer.getPlaybackParams();
                if (Math.abs(params.getSpeed() - desiredSpeed) > 0.05f) {
                    params.setSpeed(desiredSpeed);
                    mediaPlayer.setPlaybackParams(params);
                }
            }
            if (desiredPlaying && desiredVisible) {
                if (!mediaPlayer.isPlaying()) {
                    mediaPlayer.start();
                }
            } else {
                if (mediaPlayer.isPlaying()) {
                    mediaPlayer.pause();
                }
            }
        } catch (Throwable ignored) {}
    }

    private void releasePlayer() {
        if (mediaPlayer != null) {
            try {
                mediaPlayer.stop();
            } catch (Throwable ignored) {}
            try {
                mediaPlayer.release();
            } catch (Throwable ignored) {}
            mediaPlayer = null;
        }
    }

    @Override
    public void onSurfaceTextureAvailable(SurfaceTexture surface, int width, int height) {
        videoSurface = new Surface(surface);
        if (desiredVisible && currentAsset != null) {
            loadAndPlayAsset(currentAsset);
        }
    }

    @Override
    public void onSurfaceTextureSizeChanged(SurfaceTexture surface, int width, int height) {}

    @Override
    public boolean onSurfaceTextureDestroyed(SurfaceTexture surface) {
        releasePlayer();
        if (videoSurface != null) {
            videoSurface.release();
            videoSurface = null;
        }
        return true;
    }

    @Override
    public void onSurfaceTextureUpdated(SurfaceTexture surface) {}

    public void triggerHaptic(final int durationMs) {
        runOnUiThread(() -> {
            try {
                Vibrator v = (Vibrator) getSystemService(Context.VIBRATOR_SERVICE);
                if (v == null || !v.hasVibrator()) return;
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    v.vibrate(VibrationEffect.createOneShot(
                            Math.max(10, durationMs), VibrationEffect.DEFAULT_AMPLITUDE));
                } else {
                    v.vibrate(Math.max(10, durationMs));
                }
            } catch (Throwable ignored) {}
        });
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (mediaPlayer != null) {
            try {
                if (mediaPlayer.isPlaying()) mediaPlayer.pause();
            } catch (Throwable ignored) {}
        }
        if (livePoseView != null) {
            livePoseView.stopLive();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        configureStatusBar();
        syncPlaybackState();
        if (livePoseView != null && livePoseVisible) {
            livePoseView.startLive();
        }
    }

    @Override
    protected void onDestroy() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && backCallback != null) {
            try {
                getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(backCallback);
            } catch (Throwable ignored) {}
        }
        releasePlayer();
        detachLivePoseWindow();
        if (livePoseView != null) {
            livePoseView.releaseAll();
        }
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            configureStatusBar();
        }
    }

    private void configureStatusBar() {
        Window window = getWindow();
        if (window == null) return;
        window.clearFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        window.setStatusBarColor(android.graphics.Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            WindowManager.LayoutParams lp = window.getAttributes();
            lp.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            window.setAttributes(lp);
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false);
            WindowInsetsController controller = window.getInsetsController();
            if (controller != null) {
                controller.show(WindowInsets.Type.statusBars());
                controller.setSystemBarsAppearance(
                        0, WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS);
            }
        } else {
            View decorView = window.getDecorView();
            if (decorView != null) {
                decorView.setSystemUiVisibility(
                        View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
            }
        }
    }

    public void setStatusBarDarkIcons(final boolean lightTheme) {
        runOnUiThread(() -> {
            Window window = getWindow();
            if (window == null) return;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowInsetsController controller = window.getInsetsController();
                if (controller != null) {
                    int flag = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS;
                    controller.setSystemBarsAppearance(lightTheme ? flag : 0, flag);
                }
            } else {
                View decorView = window.getDecorView();
                if (decorView != null) {
                    int flags = View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_STABLE;
                    if (lightTheme && Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                        flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                    }
                    decorView.setSystemUiVisibility(flags);
                }
            }
        });
    }
}
