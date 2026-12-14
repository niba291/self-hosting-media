import glob
import os
import re

base = os.path.join(os.path.dirname(__file__), "..")
icons_dir = os.path.join(base, "assets", "icons")
out = os.path.join(base, "src", "components", "ui", "icons-data.ts")

entries = []
for path in sorted(glob.glob(os.path.join(icons_dir, "*.svg"))):
    name = os.path.splitext(os.path.basename(path))[0]
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    match = re.search(r'viewBox="([^"]+)"', text)
    viewbox = match.group(1) if match else "0 0 24 24"
    paths = []
    for tag in re.findall(r"<path\b[^>]*>", text):
        if 'fill="none"' in tag:
            continue
        match_d = re.search(r'\bd="([^"]+)"', tag)
        if match_d:
            paths.append(match_d.group(1))
    if not paths:
        raise SystemExit(f"sin paths: {path}")
    entries.append((name, viewbox, paths))

lines = ["export const ICON_PATHS = {"]
for name, viewbox, paths in entries:
    paths_ts = ", ".join(
        '"' + p.replace("\\", "\\\\").replace('"', '\\"') + '"' for p in paths
    )
    lines.append(f'  "{name}": {{ viewBox: "{viewbox}", paths: [{paths_ts}] }},')
lines.append("} as const;")
lines.append("")
lines.append("export type IconName = keyof typeof ICON_PATHS;")
lines.append("")

with open(out, "w", encoding="utf-8") as fh:
    fh.write("\n".join(lines))

print(f"iconos: {len(entries)} -> {out}")
