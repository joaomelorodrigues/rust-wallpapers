package com.joaomelorodrigues.rustwallpapers;

import android.app.Activity;
import android.app.WallpaperInfo;
import android.app.WallpaperManager;
import android.content.ActivityNotFoundException;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.drawable.BitmapDrawable;
import android.os.Bundle;
import android.util.DisplayMetrics;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.FrameLayout;
import android.widget.GridView;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

/** The window to choose a scene in: a picture of each, as it is on this screen now. */
public final class Picker extends Activity {
    private final Bitmap[] pictures = new Bitmap[Scenes.ALL.size()];
    private final Cards cards = new Cards();
    private DisplayMetrics screen;
    private int gap;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        screen = new DisplayMetrics();
        getWindowManager().getDefaultDisplay().getRealMetrics(screen);
        gap = (int) (12 * screen.density);

        GridView grid = new GridView(this);
        grid.setNumColumns(GridView.AUTO_FIT);
        grid.setColumnWidth((int) (100 * screen.density));
        grid.setHorizontalSpacing(gap);
        grid.setVerticalSpacing(gap);
        grid.setPadding(gap, gap, gap, gap);
        grid.setClipToPadding(false);
        grid.setAdapter(cards);
        grid.setOnItemClickListener((parent, view, scene, id) -> choose(scene));
        // The bars of the system stay clear of the grid.
        FrameLayout all = new FrameLayout(this);
        all.setFitsSystemWindows(true);
        all.addView(grid);
        setContentView(all);
        new Thread(this::draw).start();
    }

    private void draw() {
        for (int i = 0; i < pictures.length && !isDestroyed(); i++) {
            int scene = i;
            long player = Scenes.open(scene, screen.widthPixels, screen.heightPixels, screen.density);
            Bitmap picture = Scenes.bitmap(player);
            Scenes.step(player, picture, Scenes.hour(), true, false);
            Scenes.close(player);
            runOnUiThread(() -> {
                pictures[scene] = picture;
                cards.notifyDataSetChanged();
            });
        }
    }

    /** Where ours is the wallpaper already it changes at once; if not, the system shows it and asks. */
    private void choose(int scene) {
        Scenes.settings(this).edit().putString("scene", Scenes.ALL.get(scene).id).apply();
        cards.notifyDataSetChanged();
        WallpaperInfo now = WallpaperManager.getInstance(this).getWallpaperInfo();
        if (now != null && now.getPackageName().equals(getPackageName())) {
            Toast.makeText(this, Scenes.ALL.get(scene).name + " is your wallpaper", Toast.LENGTH_SHORT).show();
            return;
        }
        try {
            startActivity(new Intent(WallpaperManager.ACTION_CHANGE_LIVE_WALLPAPER)
                .putExtra(WallpaperManager.EXTRA_LIVE_WALLPAPER_COMPONENT, new ComponentName(this, Wallpaper.class)));
        } catch (ActivityNotFoundException e) {
            Toast.makeText(this, "This device has no live wallpapers", Toast.LENGTH_LONG).show();
        }
    }

    private final class Cards extends BaseAdapter {
        @Override
        public int getCount() {
            return pictures.length;
        }

        @Override
        public Object getItem(int scene) {
            return Scenes.ALL.get(scene);
        }

        @Override
        public long getItemId(int scene) {
            return scene;
        }

        @Override
        public View getView(int scene, View old, ViewGroup parent) {
            LinearLayout card = old != null ? (LinearLayout) old : card();
            BitmapDrawable picture = null;
            if (pictures[scene] != null) {
                picture = new BitmapDrawable(getResources(), pictures[scene]);
                picture.setFilterBitmap(false);
            }
            ((ImageView) card.getChildAt(0)).setImageDrawable(picture);
            Scenes.Kind kind = Scenes.ALL.get(scene);
            ((TextView) card.getChildAt(1)).setText(scene == Scenes.chosen(Picker.this) ? "✓ " + kind.name : kind.name);
            ((TextView) card.getChildAt(2)).setText(kind.line);
            return card;
        }

        private LinearLayout card() {
            LinearLayout card = new LinearLayout(Picker.this);
            card.setOrientation(LinearLayout.VERTICAL);
            ImageView picture = new ImageView(Picker.this);
            picture.setScaleType(ImageView.ScaleType.CENTER_CROP);
            card.addView(picture, ViewGroup.LayoutParams.MATCH_PARENT, (int) (260 * screen.density));
            TextView name = new TextView(Picker.this, null, 0, android.R.style.TextAppearance_Material_Body2);
            TextView line = new TextView(Picker.this, null, 0, android.R.style.TextAppearance_Material_Caption);
            name.setPadding(0, gap / 2, 0, 0);
            // Cards of a row are as tall as each other.
            name.setLines(2);
            line.setLines(3);
            card.addView(name);
            card.addView(line);
            return card;
        }
    }
}
