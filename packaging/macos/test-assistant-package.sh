#!/usr/bin/env bash
# Verify the delivered standard or preview assistant archive, not only its staging files.
# Usage: test-assistant-package.sh ARCHIVE.zip standard|preview
set -euo pipefail
[[ $# = 2 && ( "$2" = standard || "$2" = preview ) ]] || { echo "usage: $0 ARCHIVE.zip standard|preview" >&2; exit 2; }
WORK="$(mktemp -d "${TMPDIR:-/tmp}/deckcraft-package-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
ditto -x -k "$1" "$WORK"
python3 - "$WORK" "$2" "$(dirname "$0")/assistant-preview.sh" <<'CHECK'
import os, pathlib, plistlib, subprocess, sys, tempfile
root, mode = pathlib.Path(sys.argv[1]), sys.argv[2]
apps = list(root.glob("*/*.app"))
assert len(apps) == 1, apps
app = apps[0]
standard = mode == "standard"
name = "DeckCraft" if standard else "DeckCraft Assistant Preview"
assert app.name == name + ".app", app
meta = plistlib.loads((app / "Contents/Info.plist").read_bytes())
assert meta["CFBundleIdentifier"] == "ai.storyteller.deckcraft" + ("" if standard else ".assistant-preview")
assert meta["CFBundleDisplayName"] == meta["CFBundleName"] == name
assert meta["CFBundleDocumentTypes"][0]["LSHandlerRank"] == ("Owner" if standard else "Alternate")
launcher = app / "Contents/MacOS/DeckCraft"
text = launcher.read_text()
assert "--disable-updates" in text
assert ("DECKCRAFT_PROFILE_DIR" in text) != standard
if standard:
    assert isinstance(meta["CraftAssistantBridgeProtocol"], int) and meta["CraftAssistantBridgeProtocol"] > 0
    assert len(meta["CraftUpdateRepository"].split("/")) == 2
    assert meta["CraftUnderlyingTag"] == "v" + meta["DeckCraftVersion"]
    assert len(meta["CraftUnderlyingCommit"]) == 40
version = subprocess.check_output([str(launcher), "--version"], text=True).strip()
assert version == f'deckcraft {meta["DeckCraftVersion"]} ({meta["DeckCraftBuildCommit"][:8]})', version
subprocess.run(["codesign", "--verify", "--strict", "--deep", str(app)], check=True)
if standard:
    for repo, protocol in [("", ""), ("owner/repo", ""), ("", "1"), ("owner/repo", "0"), ("../repo", "1"), ("owner/repo", "1;bad")]:
        with tempfile.TemporaryDirectory() as output:
            env = dict(os.environ, CRAFT_UPDATE_REPOSITORY=repo, CRAFT_ASSISTANT_BRIDGE_PROTOCOL=protocol)
            result = subprocess.run([sys.argv[3], "--standard", "--binary", str(app / "Contents/MacOS/DeckCraft-native"),
                                     "--version", meta["DeckCraftVersion"], "--build-sha", meta["DeckCraftBuildCommit"],
                                     "--output-dir", output], env=env, capture_output=True, text=True)
            assert result.returncode == 2 and "assistant metadata requires" in result.stderr, result.stderr
            assert not list(pathlib.Path(output).iterdir())
print(f"PASS: {mode} archive identity, profile, update guard, source and signature" + ("; invalid metadata rejected" if standard else ""))
CHECK
