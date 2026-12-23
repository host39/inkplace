#!/usr/bin/env bash
# Runs a command next to a fresh Android emulator on a GitHub runner, which has KVM and the SDK.
#
# Usage: emulator.sh <command> [argument]...
set -euo pipefail

image='system-images;android-35;google_apis;x86_64'
tools="$(find "$ANDROID_HOME/cmdline-tools" -maxdepth 3 -name sdkmanager | sort -V | tail -n 1)"
export PATH="$(dirname "$tools"):$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools:$PATH"
export ANDROID_USER_HOME="$RUNNER_TEMP/android" ANDROID_AVD_HOME="$RUNNER_TEMP/android/avd"
mkdir -p "$ANDROID_AVD_HOME"

sudo chmod 666 /dev/kvm
sdkmanager emulator "$image" >/dev/null
echo no | avdmanager create avd --force --name inkspace --package "$image" --device pixel_7

emulator -avd inkspace -no-window -no-audio -no-snapshot -no-boot-anim -gpu swiftshader_indirect \
  >"$RUNNER_TEMP/emulator.log" 2>&1 &
trap 'kill %1 2>/dev/null || true' EXIT
# Android says that it booted some seconds before it has a network.
# shellcheck disable=SC2016
if ! timeout 240 adb wait-for-device shell '
  until [ "$(getprop sys.boot_completed)" = 1 ]; do sleep 1; done
  until dumpsys connectivity | grep -q "Active default network: [0-9]"; do sleep 1; done
'; then
  cat "$RUNNER_TEMP/emulator.log"
  exit 1
fi

"$@"
