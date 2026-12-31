package com.joaomelorodrigues.rustwallpapers;

import android.animation.ValueAnimator;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.service.wallpaper.WallpaperService;
import android.view.SurfaceHolder;

/** The chosen scene, behind the icons and on the lock screen. */
public final class Wallpaper extends WallpaperService {
    @Override
    public Engine onCreateEngine() {
        return new Screen();
    }

    private final class Screen extends Engine implements SharedPreferences.OnSharedPreferenceChangeListener {
        /** As in src/scenes.rs. */
        private static final long FRAME = 1000 / 15;

        private final Handler handler = new Handler(Looper.getMainLooper());
        private final Runnable tick = this::tick;
        private long player;
        private Bitmap bitmap;
        private int width, height;

        @Override
        public void onCreate(SurfaceHolder holder) {
            Scenes.settings(Wallpaper.this).registerOnSharedPreferenceChangeListener(this);
        }

        @Override
        public void onSharedPreferenceChanged(SharedPreferences settings, String key) {
            if (width > 0) open();
        }

        @Override
        public void onSurfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            this.width = width;
            this.height = height;
            open();
        }

        @Override
        public void onVisibilityChanged(boolean visible) {
            handler.removeCallbacks(tick);
            if (player == 0) return;
            if (visible) tick();
            else Scenes.step(player, bitmap, 0, false, false);
        }

        @Override
        public void onSurfaceDestroyed(SurfaceHolder holder) {
            close();
            width = 0;
        }

        @Override
        public void onDestroy() {
            Scenes.settings(Wallpaper.this).unregisterOnSharedPreferenceChangeListener(this);
            close();
        }

        private void open() {
            close();
            player = Scenes.open(Scenes.chosen(Wallpaper.this), width, height, getResources().getDisplayMetrics().density);
            bitmap = Scenes.bitmap(player);
            // One frame even when hidden, so that there is never a black screen to come back to.
            tick();
        }

        private void close() {
            handler.removeCallbacks(tick);
            if (player != 0) Scenes.close(player);
            player = 0;
        }

        private void tick() {
            long started = SystemClock.uptimeMillis();
            // Also off while the battery saver is on.
            boolean calm = !ValueAnimator.areAnimatorsEnabled();
            if (Scenes.step(player, bitmap, Scenes.hour(), true, calm)) show();
            if (isVisible()) handler.postAtTime(tick, started + (calm ? 1000 : FRAME));
        }

        private void show() {
            SurfaceHolder holder = getSurfaceHolder();
            if (!holder.getSurface().isValid()) return;
            Canvas canvas = holder.lockHardwareCanvas();
            if (canvas == null) return;
            try {
                // Whole pixels: the scene is as wide as it takes to cover the surface with them.
                int pixel = (width + bitmap.getWidth() - 1) / bitmap.getWidth();
                canvas.scale(pixel, pixel);
                canvas.drawBitmap(bitmap, 0, 0, null);
            } finally {
                holder.unlockCanvasAndPost(canvas);
            }
        }
    }
}
