package io.github.headtr1ck.game3;

import android.app.ActivityManager.RunningAppProcessInfo;
import android.app.ApplicationExitInfo;
import android.content.Context;
import android.os.Build;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.Date;

/** What Android remembers of how the game ended, as text. */
final class CrashReport {
    private static final int FRAMES = 40;

    static boolean isCrash(ApplicationExitInfo exit) {
        switch (exit.getReason()) {
            case ApplicationExitInfo.REASON_CRASH:
            case ApplicationExitInfo.REASON_CRASH_NATIVE:
            case ApplicationExitInfo.REASON_ANR:
            case ApplicationExitInfo.REASON_INITIALIZATION_FAILURE:
                return true;
            case ApplicationExitInfo.REASON_SIGNALED:
                // 9 is how the game ends itself, and how Android ends what it needs no longer
                return exit.getStatus() != 9;
            case ApplicationExitInfo.REASON_LOW_MEMORY:
                // quite usual for a game that waits in the background
                return exit.getImportance() <= RunningAppProcessInfo.IMPORTANCE_FOREGROUND;
            default:
                return false;
        }
    }

    /** What the game itself wrote before it ended. */
    static File note(Context context) {
        return new File(context.getFilesDir(), "trouble.txt");
    }

    static String version(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).versionName;
        } catch (Exception e) {
            return "unknown";
        }
    }

    /** `exit` is null if Android knows of no crash. */
    static String write(Context context, ApplicationExitInfo exit) {
        StringBuilder out = new StringBuilder();
        out.append("Emberhex TD, now ").append(version(context)).append('\n');
        out.append(Build.MODEL).append(", Android ").append(Build.VERSION.RELEASE).append(", ").append(Build.ID).append('\n');
        if (exit != null) {
            describe(exit, out);
        }
        File note = note(context);
        try {
            if (note.exists()) {
                out.append('\n').append(new Date(note.lastModified())).append('\n');
                out.append(new String(Files.readAllBytes(note.toPath()), StandardCharsets.UTF_8));
                note.delete();
            }
        } catch (IOException e) {
            out.append("\nthe note can't be read: ").append(e).append('\n');
        }
        if (exit != null) {
            trace(exit, out);
        }
        return out.toString();
    }

    private static void describe(ApplicationExitInfo exit, StringBuilder out) {
        out.append(new Date(exit.getTimestamp())).append('\n');
        out.append("reason ").append(exit.getReason()).append(", status ").append(exit.getStatus());
        out.append(", memory ").append(exit.getRss() / 1024).append(" MB\n");
        if (exit.getDescription() != null) {
            out.append(exit.getDescription()).append('\n');
        }
    }

    private static void trace(ApplicationExitInfo exit, StringBuilder out) {
        try (InputStream trace = exit.getTraceInputStream()) {
            if (trace != null) {
                byte[] bytes = all(trace);
                if (exit.getReason() == ApplicationExitInfo.REASON_CRASH_NATIVE) {
                    tombstone(new Message(bytes), out);
                } else {
                    out.append('\n').append(new String(bytes, 0, Math.min(bytes.length, 12000), StandardCharsets.UTF_8));
                }
            }
        } catch (Exception e) {
            out.append("\nthe trace can't be read: ").append(e).append('\n');
        }
    }

    private static byte[] all(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] part = new byte[16384];
        for (int n; (n = in.read(part)) > 0; ) {
            out.write(part, 0, n);
        }
        return out.toByteArray();
    }

    /** The numbers are those of Android's tombstone.proto. */
    private static void tombstone(Message all, StringBuilder out) {
        for (Message signal : all.messages(10)) {
            out.append("\nsignal ").append(signal.number(1)).append(' ').append(signal.text(2)).append(' ').append(signal.text(4)).append('\n');
        }
        if (!all.text(14).isEmpty()) {
            out.append("abort message: ").append(all.text(14)).append('\n');
        }
        for (Message cause : all.messages(15)) {
            out.append("cause: ").append(cause.text(1)).append('\n');
        }
        long died = all.number(6);
        for (Message entry : all.messages(16)) {
            if (entry.number(1) != died) {
                continue;
            }
            for (Message thread : entry.messages(2)) {
                out.append("\nthread ").append(thread.text(2)).append('\n');
                int n = 0;
                for (Message frame : thread.messages(4)) {
                    if (n == FRAMES) {
                        break;
                    }
                    String file = frame.text(6);
                    out.append('#').append(n++).append(' ').append(file.substring(file.lastIndexOf('/') + 1));
                    out.append(" +0x").append(Long.toHexString(frame.number(1))).append(' ').append(frame.text(4)).append('\n');
                }
            }
        }
    }

    /** As much of protobuf as it takes to read a tombstone. */
    private static final class Message {
        private final List<Integer> fields = new ArrayList<>();
        private final List<Object> values = new ArrayList<>();
        private final byte[] bytes;
        private int at;

        Message(byte[] bytes) {
            this.bytes = bytes;
            while (at < bytes.length) {
                long key = varint();
                Object value;
                switch ((int) (key & 7)) {
                    case 0:
                        value = varint();
                        break;
                    case 1:
                        value = null;
                        at += 8;
                        break;
                    case 2:
                        int size = (int) varint();
                        if (size < 0 || size > bytes.length - at) {
                            return;
                        }
                        value = java.util.Arrays.copyOfRange(bytes, at, at + size);
                        at += size;
                        break;
                    case 5:
                        value = null;
                        at += 4;
                        break;
                    default:
                        return;
                }
                fields.add((int) (key >>> 3));
                values.add(value);
            }
        }

        private long varint() {
            long value = 0;
            for (int shift = 0; at < bytes.length && shift < 64; shift += 7) {
                byte b = bytes[at++];
                value |= (long) (b & 0x7f) << shift;
                if (b >= 0) {
                    break;
                }
            }
            return value;
        }

        List<Message> messages(int field) {
            List<Message> found = new ArrayList<>();
            for (int i = 0; i < fields.size(); i++) {
                if (fields.get(i) == field && values.get(i) instanceof byte[]) {
                    found.add(new Message((byte[]) values.get(i)));
                }
            }
            return found;
        }

        long number(int field) {
            int i = fields.indexOf(field);
            return i >= 0 && values.get(i) instanceof Long ? (Long) values.get(i) : 0;
        }

        String text(int field) {
            int i = fields.indexOf(field);
            return i >= 0 && values.get(i) instanceof byte[] ? new String((byte[]) values.get(i), StandardCharsets.UTF_8) : "";
        }
    }
}
