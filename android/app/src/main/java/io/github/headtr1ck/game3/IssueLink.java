package io.github.headtr1ck.game3;

import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;

/** Links to GitHub's forms for problems and ideas, with all in them that the game and the phone know themselves. */
final class IssueLink {
    private static final String FORM = "https://github.com/headtr1ck/emberhex-td/issues/new";
    /** GitHub takes no more, and who isn't logged in there is sent on with the whole link wrapped into another. */
    private static final int LONGEST = 6000;
    private static final String CUT = "\n(The rest did not fit. All of it is in the clipboard: paste it here instead.)";

    final Uri uri;
    /** whether the report had to be cut */
    final boolean cut;

    IssueLink(Context context, String report) {
        Uri whole = with(context, report);
        cut = tooLong(whole);
        int length = report.length();
        while (tooLong(whole) && length > 0) {
            length = Math.max(report.lastIndexOf('\n', length - 1), 0);
            whole = with(context, report.substring(0, length) + CUT);
        }
        uri = whole;
    }

    private static boolean tooLong(Uri uri) {
        return Uri.encode(uri.toString()).length() > LONGEST;
    }

    /** The names are those of the fields in .github/ISSUE_TEMPLATE/problem.yml. */
    private static Uri with(Context context, String report) {
        return phone(Uri.parse(FORM)).buildUpon()
                .appendQueryParameter("template", "problem.yml")
                .appendQueryParameter("title", "Crash on " + Build.MODEL)
                .appendQueryParameter("version", CrashReport.version(context))
                .appendQueryParameter("report", report)
                .build();
    }

    /** The same link, with the phone and its Android in it. */
    static Uri phone(Uri uri) {
        return uri.buildUpon()
                .appendQueryParameter("phone", Build.MANUFACTURER + " " + Build.MODEL)
                .appendQueryParameter("android", Build.VERSION.RELEASE)
                .build();
    }

    /** Opens it in the browser, even if there is an app for GitHub: that may not fill in the form. */
    static Intent open(Uri uri) {
        Intent open = new Intent(Intent.ACTION_VIEW, uri).addCategory(Intent.CATEGORY_BROWSABLE);
        open.setSelector(new Intent(Intent.ACTION_VIEW, Uri.fromParts("https", "", null)).addCategory(Intent.CATEGORY_BROWSABLE));
        return open;
    }
}
