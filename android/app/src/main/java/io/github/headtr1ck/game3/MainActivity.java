package io.github.headtr1ck.game3;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.os.Bundle;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/**
 * Starts the game. If it died the last time, this first shows what Android knows about it: before the
 * game is loaded, so that it works even if the game can't start at all. Nothing is sent by itself.
 */
public class MainActivity extends Activity {
    private static final String SEEN = "crash_seen";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        String report = null;
        try {
            report = unseen();
        } catch (Exception e) {
            // a report that can't be read must not keep anybody from playing
        }
        if (report == null) {
            play();
        } else {
            show(report);
        }
    }

    private void play() {
        startActivity(new Intent(this, PlayActivity.class));
        finish();
    }

    /** What is known of the last crash, if it was not shown yet, or null. */
    private String unseen() {
        SharedPreferences kept = getSharedPreferences("start", MODE_PRIVATE);
        long seen = kept.getLong(SEEN, 0);
        for (ApplicationExitInfo exit : getSystemService(ActivityManager.class).getHistoricalProcessExitReasons(null, 0, 10)) {
            if (exit.getTimestamp() <= seen) {
                break;
            }
            if (CrashReport.isCrash(exit)) {
                kept.edit().putLong(SEEN, exit.getTimestamp()).apply();
                return CrashReport.write(this, exit);
            }
        }
        // the game can also give up in good order, and leave a note
        return CrashReport.note(this).exists() ? CrashReport.write(this, null) : null;
    }

    private void show(String report) {
        int gap = Math.round(16 * getResources().getDisplayMetrics().density);
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setBackgroundColor(Color.rgb(13, 10, 30));
        page.setPadding(gap, 3 * gap, gap, 2 * gap);

        page.addView(text("The game crashed last time", 22, Color.WHITE));
        page.addView(text("This is what is known about it. It helps to get it fixed. Nothing is sent by itself, and what you post on GitHub can be read by everybody.", 15, Color.rgb(166, 158, 201)));

        TextView details = text(report, 11, Color.rgb(214, 210, 235));
        details.setTypeface(Typeface.MONOSPACE);
        details.setTextIsSelectable(true);
        ScrollView scroll = new ScrollView(this);
        scroll.addView(details);
        page.addView(scroll, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1));

        page.addView(button("Report it on GitHub", () -> {
            IssueLink link = new IssueLink(this, report);
            if (link.cut) {
                getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Emberhex TD crash", report));
            }
            try {
                startActivity(IssueLink.open(link.uri));
            } catch (ActivityNotFoundException e) {
                share(report); // there is no browser
            }
        }));
        page.addView(button("Share the report", () -> share(report)));
        page.addView(button("Play", this::play));
        setContentView(page);
    }

    private void share(String report) {
        Intent send = new Intent(Intent.ACTION_SEND).setType("text/plain");
        send.putExtra(Intent.EXTRA_SUBJECT, "Emberhex TD crash");
        send.putExtra(Intent.EXTRA_TEXT, report);
        startActivity(Intent.createChooser(send, null));
    }

    private TextView text(String words, float size, int colour) {
        TextView view = new TextView(this);
        view.setText(words);
        view.setTextSize(size);
        view.setTextColor(colour);
        view.setPadding(0, 0, 0, Math.round(10 * getResources().getDisplayMetrics().density));
        return view;
    }

    private Button button(String words, Runnable what) {
        Button button = new Button(this);
        button.setText(words);
        button.setOnClickListener(v -> what.run());
        return button;
    }
}
