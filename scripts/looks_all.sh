#!/bin/bash
# All nine mockups, and one sheet of them beside the game as it is (now1.png, now2.png must lie there).
cd "$(dirname "$0")/.." || exit 1; O=$PWD/out/share/looks
for l in a b c; do n=1; for k in night day layout; do scripts/looks.sh $l $k "$O/$l${n}_$k.png" | grep -vE 'leaked|looks: '; n=$((n+1)); done; done
python3 - "$O" <<'P'
import sys, os
from PIL import Image, ImageDraw, ImageFont
O = sys.argv[1]; W, H, G, L = 780, 439, 15, 46
f = ImageFont.truetype('tools/artgen/fonts/jersey-10.ttf', 40)
rows = [('Now', ['now1', 'now2', None]), ('A  Lantern-lit depths', ['a1_night', 'a2_day', 'a3_layout']), ('B  Painted diorama', ['b1_night', 'b2_day', 'b3_layout']), ('C  Illuminated woodcut', ['c1_night', 'c2_day', 'c3_layout'])]
o = Image.new('RGB', (W * 3 + G * 4, (H + L + G) * 4 + G), (18, 18, 26)); d = ImageDraw.Draw(o)
for r, (t, n) in enumerate(rows):
    y = G + r * (H + L + G); d.text((G, y), t, font=f, fill=(236, 226, 200))
    for i, p in enumerate(n):
        if p: o.paste(Image.open(f'{O}/{p}.png').convert('RGB').resize((W, H), Image.LANCZOS), (G + i * (W + G), y + L))
o.save(f'{O}/overview.jpg', quality=90)
P
