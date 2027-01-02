package io.github.headtr1ck.game3;

import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;

/**
 * Links to a new issue on GitHub, with all in it that the game and the phone know themselves. It is in the words of the
 * issue and not in the fields of a form, since GitHub's own app, which may open the link, knows nothing of those.
 */
final class IssueLink {
    private static final String NEW = "https://github.com/headtr1ck/emberhex-td/issues/new";
    /** GitHub takes no more, and who isn't logged in there is sent on with the whole link wrapped into another. */
    private static final int LONGEST = 6000;
    private static final String CUT = "(The rest did not fit. All of it is in the clipboard: paste it here instead.)";

    final Uri uri;
    /** whether the report had to be cut */
    final boolean cut;

    /** About a crash. */
    IssueLink(String report) {
        Uri whole = with(report, "");
        cut = tooLong(whole);
        int length = report.length();
        while (tooLong(whole) && length > 0) {
            length = Math.max(report.lastIndexOf('\n', length - 1), 0);
            whole = with(report.substring(0, length), CUT);
        }
        uri = whole;
    }

    private static boolean tooLong(Uri uri) {
        return Uri.encode(uri.toString()).length() > LONGEST;
    }

    private static Uri with(String report, String after) {
        String body = "What were you doing when it happened?\n\n\n\n```\n" + report.trim() + "\n```\n" + after;
        return Uri.parse(NEW).buildUpon()
                .appendQueryParameter("title", "Crash on " + Build.MODEL)
                .appendQueryParameter("body", body)
                .build();
    }

    /** The link the game made (see feedback.rs), which ends with the words of the issue: the phone is added to them. */
    static Uri phone(String address) {
        return Uri.parse(address + Uri.encode("\nPhone: " + Build.MANUFACTURER + " " + Build.MODEL + "\nAndroid: " + Build.VERSION.RELEASE));
    }

    /** Opens it in whatever opens links on this phone. */
    static Intent open(Uri uri) {
        return new Intent(Intent.ACTION_VIEW, uri);
    }
}
