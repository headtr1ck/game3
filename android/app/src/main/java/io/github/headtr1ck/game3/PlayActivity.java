package io.github.headtr1ck.game3;

import android.content.ActivityNotFoundException;
import android.graphics.Rect;
import android.net.Uri;
import android.os.Bundle;
import android.os.Process;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.Display;
import android.view.DisplayCutout;
import android.view.RoundedCorner;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.Toast;

import com.google.androidgamesdk.GameActivity;

/**
 * The game itself. Its process ends with it: the engine keeps a handle to the activity it was started
 * with, so a second start in the same process would crash.
 */
public class PlayActivity extends GameActivity {
    static {
        System.loadLibrary("game3");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        tellOfHole();
        super.onCreate(savedInstanceState);
        hideSystemBars();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** Also called by the engine when the game has ended. */
    @Override
    public void finish() {
        super.finish();
        Process.killProcess(Process.myPid());
    }

    @Override
    protected void onDestroy() {
        // before the engine is asked to end, for which it would let us wait
        Process.killProcess(Process.myPid());
        super.onDestroy();
    }

    /**
     * Where the hole of the camera is, and how round the corners of the screen are, for the game to read (see ui.rs).
     * It has to be there before the game begins: later its threads might be reading the environment.
     */
    private void tellOfHole() {
        Display display = getDisplay();
        DisplayCutout cutout = display == null ? null : display.getCutout();
        if (cutout == null || cutout.getBoundingRectTop().isEmpty()) {
            return;
        }
        Rect hole = cutout.getBoundingRectTop();
        RoundedCorner corner = display.getRoundedCorner(RoundedCorner.POSITION_TOP_LEFT);
        int round = corner == null ? 0 : corner.getRadius();
        try {
            Os.setenv("GAME3_HOLE", hole.left + " " + hole.top + " " + hole.right + " " + hole.bottom + " " + round, true);
        } catch (ErrnoException e) {
            Log.w("game3", "the game doesn't know of the camera's hole", e);
        }
    }

    /** Called by the game (see feedback.rs), from a thread of its own. */
    public void openForm(String address) {
        runOnUiThread(() -> {
            try {
                startActivity(IssueLink.open(IssueLink.phone(Uri.parse(address))));
            } catch (ActivityNotFoundException e) {
                Toast.makeText(this, "There is no browser on this phone", Toast.LENGTH_LONG).show();
            }
        });
    }

    private void hideSystemBars() {
        WindowInsetsController bars = getWindow().getDecorView().getWindowInsetsController();
        if (bars != null) {
            bars.setSystemBarsBehavior(
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            bars.hide(WindowInsets.Type.systemBars());
        }
    }
}
