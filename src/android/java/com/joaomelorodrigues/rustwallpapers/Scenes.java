package com.joaomelorodrigues.rustwallpapers;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import java.time.LocalTime;
import java.util.ArrayList;
import java.util.List;

/** The scenes, which are in Rust: src/android/mod.rs has the other side of these. */
final class Scenes {
    static {
        System.loadLibrary("rust_wallpapers");
    }

    static native String about(int scene);
    static native long open(int scene, int width, int height, float density);
    static native int width(long player);
    static native int height(long player);
    static native boolean step(long player, Bitmap bitmap, double hour, boolean visible, boolean calm);
    static native void close(long player);

    static final class Kind {
        final String id, name, line;

        Kind(String about) {
            String[] rows = about.split("\n");
            id = rows[0];
            name = rows[1];
            line = rows[2];
        }
    }

    static final List<Kind> ALL = new ArrayList<>();
    static {
        for (String about; (about = about(ALL.size())) != null; ) ALL.add(new Kind(about));
    }

    static SharedPreferences settings(Context context) {
        return context.getSharedPreferences("settings", Context.MODE_PRIVATE);
    }

    /** The place in ALL of the scene that was chosen; the first, if none was. */
    static int chosen(Context context) {
        String id = settings(context).getString("scene", "");
        for (int i = 0; i < ALL.size(); i++) if (ALL.get(i).id.equals(id)) return i;
        return 0;
    }

    static Bitmap bitmap(long player) {
        return Bitmap.createBitmap(width(player), height(player), Bitmap.Config.ARGB_8888);
    }

    /** The time of day here, in hours. */
    static double hour() {
        return LocalTime.now().toSecondOfDay() / 3600.;
    }
}
