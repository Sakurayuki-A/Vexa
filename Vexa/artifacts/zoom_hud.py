from PIL import Image

src = Image.open(r"D:\program\BLayer\nv-glayer\artifacts\hud_preview.png").convert("RGB")
regions = [
    ("PLAYER VITALS", (4, 6, 360, 150)),
    ("DAMAGE NUMBERS", (560, 300, 760, 420)),
    ("AMMO 24/120", (4, 600, 300, 716)),
]
SCALE = 3
GAP = 10
tiles = []
for name, box in regions:
    crop = src.crop(box)
    up = crop.resize((crop.width * SCALE, crop.height * SCALE), Image.NEAREST)
    tiles.append(up)

maxw = max(t.width for t in tiles)
totalh = sum(t.height for t in tiles) + GAP * (len(tiles) - 1)
out = Image.new("RGB", (maxw, totalh), (20, 20, 24))
y = 0
for t in tiles:
    out.paste(t, (0, y))
    y += t.height + GAP
out.save(r"D:\program\BLayer\nv-glayer\artifacts\hud_zoom.png")
print("saved", out.size)