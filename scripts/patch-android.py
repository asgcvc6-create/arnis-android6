#!/usr/bin/env python3
"""Applies the Arnis changes to the Android project that `cargo tauri android init` generated.

  * permissions (storage, wake lock) and application flags in AndroidManifest.xml
  * MainActivity.kt: asks for storage access so worlds can be saved to Download/Arnis
  * launcher icons and the Arabic app name (android-overlay/res)
  * targetSdk 34, so the system bars do not draw over the web page
  * release builds are signed with the debug key, so the APK installs without a keystore

Safe to run again. Run from the project root:  python3 scripts/patch-android.py
"""
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "gen" / "android" / "app"
OVERLAY = ROOT / "android-overlay"
MAIN = APP / "src" / "main"


def warn(msg):
    print("patch-android: WARNING:", msg, file=sys.stderr)


def patch_manifest():
    path = MAIN / "AndroidManifest.xml"
    if not path.exists():
        return warn("AndroidManifest.xml not found")
    xml = path.read_text(encoding="utf-8")
    perms = [
        '<uses-permission android:name="android.permission.MANAGE_EXTERNAL_STORAGE" />',
        '<uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" android:maxSdkVersion="32" />',
        '<uses-permission android:name="android.permission.WRITE_EXTERNAL_STORAGE" android:maxSdkVersion="32" />',
        '<uses-permission android:name="android.permission.WAKE_LOCK" />',
    ]
    missing = [p for p in perms if re.search(re.escape(p.split('"')[1]), xml) is None]
    if missing:
        block = "".join("    %s\n" % p for p in missing)
        xml = re.sub(r"(\s*)<application", lambda m: "\n" + block + "\n    <application", xml, count=1)
    app_attrs = {
        "android:largeHeap": "true",
        "android:requestLegacyExternalStorage": "true",
        "android:supportsRtl": "true",
    }
    m = re.search(r"<application\b[^>]*>", xml)
    if m:
        tag = m.group(0)
        new = tag
        for k, v in app_attrs.items():
            if k + "=" in new:
                new = re.sub(re.escape(k) + r'="[^"]*"', '%s="%s"' % (k, v), new)
            else:
                new = new.replace("<application", '<application\n        %s="%s"' % (k, v), 1)
        xml = xml.replace(tag, new, 1)
    else:
        warn("no <application> tag in the manifest")
    path.write_text(xml, encoding="utf-8")
    print("patched AndroidManifest.xml")


def patch_activity():
    found = list((MAIN / "java").rglob("MainActivity.kt"))
    if not found:
        return warn("MainActivity.kt not found")
    path = found[0]
    m = re.search(r"^package\s+([\w.]+)", path.read_text(encoding="utf-8"), flags=re.M)
    package = m.group(1) if m else "app.arnis.mobile"
    tpl = (OVERLAY / "MainActivity.kt.tpl").read_text(encoding="utf-8")
    path.write_text(tpl.replace("__PACKAGE__", package), encoding="utf-8")
    print("wrote", path.relative_to(ROOT))


def copy_resources():
    res = MAIN / "res"
    count = 0
    for src in (OVERLAY / "res").rglob("*"):
        if src.is_file():
            dst = res / src.relative_to(OVERLAY / "res")
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dst)
            count += 1
    # An adaptive-icon XML would paint over the PNGs with its own background; keep them consistent.
    print("copied", count, "resource files")


def patch_gradle():
    for name in ("build.gradle.kts", "build.gradle"):
        path = APP / name
        if path.exists():
            break
    else:
        return warn("app/build.gradle(.kts) not found")
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"targetSdk(Version)?(\s*=\s*|\s+)\d+", lambda m: "targetSdk%s%s34" % (m.group(1) or "", m.group(2)), text)
    marker = "// arnis: sign release builds with the debug key"
    if marker not in text and name.endswith(".kts"):
        text += (
            "\n%s\nandroid {\n    buildTypes {\n        getByName(\"release\") {\n"
            "            signingConfig = signingConfigs.getByName(\"debug\")\n        }\n    }\n}\n" % marker
        )
    elif marker not in text:
        warn("build.gradle is Groovy: sign the release build yourself")
    path.write_text(text, encoding="utf-8")
    print("patched", path.relative_to(ROOT))


def main():
    if not APP.exists():
        sys.exit("gen/android/app not found: run `cargo tauri android init` first")
    patch_manifest()
    patch_activity()
    copy_resources()
    patch_gradle()


if __name__ == "__main__":
    main()
