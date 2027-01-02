#!/bin/bash
# launch.sh game.apk: installs the game on a fresh emulator, plays, comes back to it, kills it and
# reads the crash report; logs and pictures go to launch/. Fails if the game does not stay alive. For the
# runners of GitHub.
set -u
apk=$1
app=io.github.headtr1ck.game3
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools:$PATH"
export ANDROID_AVD_HOME="$PWD/avd"
mkdir -p launch "$ANDROID_AVD_HOME"
image="system-images;android-35;google_apis;x86_64"
yes 2>/dev/null | sdkmanager --install "$image" emulator platform-tools > launch/sdk.txt 2>&1
echo no | avdmanager create avd -n phone -k "$image" -d pixel_6 --force
emulator -avd phone -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect -memory 6144 -cores 4 > launch/emulator.txt 2>&1 &
timeout 600 adb wait-for-device shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done' || { tail -40 launch/emulator.txt; exit 1; }
adb shell getprop ro.product.cpu.abilist
adb shell settings put secure immersive_mode_confirmations confirmed
adb install "$apk" || exit 1
shot() { adb exec-out screencap -p > launch/$1.png; echo "$1: pid $(adb shell pidof $app || echo gone), $(adb shell dumpsys activity activities | grep -m1 -oE 'topResumedActivity.*' )"; }
wrong=0
# must PID WHEN: the game still runs, and in the process it began with
must() {
  now=$(adb shell pidof $app)
  [ -n "$now" ] && [ "$now" = "$1" ] || { echo "::error::$2: the game is gone (it was $1, now it is ${now:-nothing})"; wrong=1; }
}
# seen WHEN: the game is what one sees, and not the black window in front of it. If not, where all its threads are
seen() {
  adb shell dumpsys activity activities | grep -m1 topResumedActivity | grep -q PlayActivity && return
  echo "::warning::$1: the game does not come back"
  adb shell debuggerd -b $(adb shell pidof $app) > "launch/stuck${1// /_}.txt"
}
adb root > /dev/null; sleep 4; adb wait-for-device
adb logcat -c
adb shell am start -W -n $app/.MainActivity
sleep 5; first=$(adb shell pidof $app)
for t in 1 2 3 4 5; do sleep 40; shot play$t; done
must "$first" "In the menu"
echo "== to GitHub with feedback and back"
adb shell 'echo "chrome --disable-fre --no-first-run --no-default-browser-check" > /data/local/tmp/chrome-command-line'
adb shell am set-debug-app --persistent com.android.chrome
# browser: it is there, and what it was asked for
browser() {
  adb shell dumpsys activity activities | grep -oE 'dat=https://github[^ ]*' | sort -u | head -3
  adb shell dumpsys activity activities | grep -m1 topResumedActivity | grep -q $app && echo "::warning::The browser did not open"
}
# Settings, Feedback, Something is wrong (held for a while, since there are few pictures a second here, and the first two
# twice, since some get lost: there is nothing in the same place on the next page)
for at in "924 2220" "924 2220" "540 1138" "540 1138" "540 374"; do adb shell input swipe $at $at 900; sleep 8; shot "tell${at##* }"; done
sleep 15; shot tell; browser
adb shell am force-stop com.android.chrome
adb shell monkey -p $app -c android.intent.category.LAUNCHER 1 > /dev/null; sleep 20; shot told
must "$first" "Back from the browser"; seen "Back from the browser"
echo "== back from the home screen by its icon"
adb shell input keyevent HOME; sleep 6
adb shell monkey -p $app -c android.intent.category.LAUNCHER 1 > /dev/null; sleep 25; shot back
must "$first" "Back from the home screen"; seen "Back from the home screen"
echo "== killed like by a fault in the driver"
# (begun anew: the graphics of the emulator often hang after the home screen, and Android starts a game that dies then
# again by itself, which shows the report before anybody looks)
adb shell am force-stop $app; adb shell am start -W -n $app/.MainActivity; sleep 60; shot anew
adb shell kill -11 $(adb shell pidof $app); sleep 15
adb shell am force-stop $app
adb shell am start -W -n $app/.MainActivity; sleep 8; shot report
adb shell uiautomator dump /sdcard/ui.xml > /dev/null; adb shell cat /sdcard/ui.xml | grep -oE 'text="[^"]*"' | sed 's/&#10;/\n/g' | head -80
# touch_on WORDS: the button with these words in the crash report
touch_on() {
  at=$(adb shell cat /sdcard/ui.xml | tr '>' '\n' | grep -i "text=\"$1\"" | grep -oE 'bounds="[^"]*"' | grep -oE '[0-9]+' | tr '\n' ' ')
  [ -n "$at" ] || { echo "::error::There is no button \"$1\""; wrong=1; return; }
  set -- $at; adb shell input tap $((($1 + $3) / 2)) $((($2 + $4) / 2))
}
echo "== to GitHub with the crash and back"
touch_on "report it on github"; sleep 25; shot form
browser
adb shell am start -W -n $app/.MainActivity --activity-reorder-to-front > /dev/null; adb shell am force-stop com.android.chrome; sleep 3; shot again
echo "== and on to the game"
touch_on play; sleep 5; second=$(adb shell pidof $app)
sleep 60; shot after
must "$second" "After a crash"
adb logcat -d > launch/log.txt
grep -q "panicked at" launch/log.txt && { echo "::error::The game panicked"; wrong=1; }
grep -E "RustStdoutStderr|AndroidRuntime|F DEBUG|F libc" launch/log.txt | cut -c1-300 | tail -90
adb shell dumpsys activity exit-info $app | tee launch/exit.txt
exit $wrong
