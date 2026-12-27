"""Regenerates every icon from one description: python tools/make_icon.py
Needs Pillow. Set WINDRES=/path/to/llvm-windres to also rebuild the Windows
resource object."""
import io, math, os, pathlib, random, re, struct, subprocess
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
# The game in one picture: a piece over the very gap it fits, and the board
# already evaporating from the top, as in the start animation.
# There is one icon per theme, with the colors from src/draw.rs; src/splash.rs
# shows the same layout.
BOARD = ['vv.c', 'v..c', 'v.cc', 'vvcc']
GAP = [(2, 0), (1, 1), (2, 1), (1, 2)]
LIFT, SCALE = 0.36, 1.1  # how far off its place the piece hovers, and its size
SHADOW = '#0E0C20'
UNIT = 256  # pixels per cell while drawing


def themes():
    source = (ROOT / 'src/draw.rs').read_text(encoding='utf-8')
    for text in source[source.index('pub static THEMES'):].split('Theme {')[1:]:
        color = lambda name: ['#' + c for c in re.findall(r'0x(\w{6})', re.search(rf'\b{name}: (.*)', text)[1])]
        yield color('well')[0], color('cell')[0], *color('icon')


def make_block(size=UNIT):
    """Shade and outline of a block: the formula of `tile_texture` in src/draw.rs."""
    def sdf(x, y, half, r):
        dx, dy = abs(x) - (half - r), abs(y) - (half - r)
        return math.hypot(max(dx, 0), max(dy, 0)) + min(max(dx, dy), 0) - r
    shade, shape = Image.new('L', (size, size)), Image.new('L', (size, size))
    for py in range(size):
        for px in range(size):
            x, y = ((p + 0.5) * 128 / size - 64 for p in (px, py))
            v = 0.74
            if sdf(x, y + 5, 54, 20) < 0:
                v = 0.93 - 0.05 * y / 64
            if max(sdf(x, y + 36, 40, 40), y + 26) < 0:
                v = 1
            if y > 50:
                v = 0.62
            shade.putpixel((px, py), int(v * 255))
            shape.putpixel((px, py), int(min(max(0.5 - sdf(x, y, 63, 26), 0), 1) * 255))
    return Image.merge('RGB', (shade,) * 3), shape


SHADE, SHAPE = make_block()


def put(image, x, y, size, color, turn=0):
    """A block centered at (x, y), in cells."""
    block = ImageChops.multiply(SHADE, Image.new('RGB', SHADE.size, color))
    block.putalpha(SHAPE)
    px = round(size * UNIT)
    block = block.resize((px, px), Image.LANCZOS)
    if turn:
        block = block.rotate(turn, Image.BICUBIC, expand=True)
    layer = Image.new('RGBA', image.size, (0, 0, 0, 0))
    layer.paste(block, (round(x * UNIT - block.width / 2), round(y * UNIT - block.height / 2)))
    image.alpha_composite(layer)


def lighter(color, k):
    return '#' + ''.join(f'{round(v + (255 - v) * k):02x}' for v in bytes.fromhex(color[1:]))


def spots(margin=0):
    """Centers of the hovering piece's blocks."""
    return [(margin + 2 + LIFT + (x - 1.5) * SCALE, margin + 1.5 + LIFT + (y - 1) * SCALE) for x, y in GAP]


def board(theme, margin=0, sparks=True):
    """The board, optionally continued by whole cells beyond the picture."""
    well, cell, left, right, middle = theme
    n = 4 + 2 * margin
    image = Image.new('RGBA', (n * UNIT, n * UNIT), well)
    draw = ImageDraw.Draw(image)
    edge = 0.03 * UNIT
    for y in range(n):
        for x in range(n):
            draw.rounded_rectangle([x * UNIT + edge, y * UNIT + edge, (x + 1) * UNIT - edge, (y + 1) * UNIT - edge],
                                   0.19 * UNIT, fill=cell)
    # A soft glow of the piece's color.
    light = Image.new('L', image.size)
    ImageDraw.Draw(light).ellipse([(margin + 0.9) * UNIT, (margin + 0.4) * UNIT, (margin + 3.2) * UNIT, (margin + 2.9) * UNIT], fill=140)
    glow = Image.new('RGBA', image.size, middle)
    glow.putalpha(light.filter(ImageFilter.GaussianBlur(0.5 * UNIT)))
    image.alpha_composite(glow)
    for y in range(n):
        for x in range(n):
            column, row = x - margin, y - margin
            kind = BOARD[min(max(row, 0), 3)][min(max(column, 0), 3)]
            if kind == '.':
                continue
            color = left if kind == 'v' else right
            # The same chance for a cell whatever the margin.
            luck = random.Random(row * 16 + column + 100)
            gone = 1 - min(max((row * 0.9 + (3 - column) * 0.15) / 3.2, 0), 1)
            if not sparks:
                gone *= 0.6
            put(image, x + 0.5 + gone * luck.uniform(-0.06, 0.06), y + 0.5 - 0.12 * gone, 0.95 * (1 - 0.5 * gone),
                lighter(color, 0.35 * gone), luck.uniform(8, 28) * luck.choice((-1, 1)) * gone)
            for _ in range(round(7 * gone) if sparks else 0):
                put(image, x + 0.5 + luck.uniform(-0.5, 0.5), y + 0.35 + luck.uniform(-0.55, 0.4), luck.uniform(0.07, 0.17),
                    lighter(color, 0.3), luck.uniform(0, 90))
    return image


def piece(theme, margin=0):
    """The hovering piece with its shadow on a transparent picture."""
    n = 4 + 2 * margin
    shadow = Image.new('L', (n * UNIT, n * UNIT))
    draw = ImageDraw.Draw(shadow)
    half = SCALE / 2 - 0.02
    for x, y in spots(margin):
        draw.rounded_rectangle([(x - half) * UNIT, (y - half + 0.16) * UNIT, (x + half) * UNIT, (y + half + 0.12) * UNIT],
                               0.22 * UNIT, fill=235)
    image = Image.new('RGBA', shadow.size, SHADOW)
    image.putalpha(shadow.filter(ImageFilter.GaussianBlur(0.09 * UNIT)))
    for x, y in spots(margin):
        put(image, x, y, 0.97 * SCALE, theme[4])
    return image


def desktop(theme, sparks=True):
    image = board(theme, sparks=sparks)
    image.alpha_composite(piece(theme))
    corners = Image.new('L', image.size)
    ImageDraw.Draw(corners).rounded_rectangle([0, 0, image.width - 1, image.height - 1], 0.225 * image.width, fill=255)
    image.putalpha(corners)
    return image


def scaled(image, n):
    return image.resize((n, n), Image.LANCZOS)


def sized(i, n):
    """The icon of theme `i`; sparks would only be noise in the smallest ones."""
    return scaled((SMALL if n <= 32 else ICONS)[i], n)


def encoded(image, kind, **options):
    data = io.BytesIO()
    image.save(data, kind, **options)
    return data.getvalue()


def ico(i, sizes):
    images = [encoded(sized(i, n), 'PNG', optimize=True) for n in sizes]
    head, offset = struct.pack('<HHH', 0, 1, len(sizes)), 6 + 16 * len(sizes)
    for n, data in zip(sizes, images):
        head += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return head + b''.join(images)


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data.encode() if isinstance(data, str) else data)


THEMES = list(themes())
ICONS = [desktop(theme) for theme in THEMES]
SMALL = [desktop(theme, sparks=False) for theme in THEMES]
for i in range(len(ICONS)):  # window and taskbar
    for n in (16, 32, 64):
        write(f'assets/icon/{i}/{n}.rgba', sized(i, n).tobytes())
preview = Image.new('RGBA', (len(ICONS) * 272 - 16, 256))
for i, icon in enumerate(ICONS):
    preview.paste(scaled(icon, 256), (i * 272, 0))
write('assets/icon/preview.png', encoded(preview, 'PNG', optimize=True))
# The file itself has one fixed icon, that of the default theme.
write('windows/kubiko.ico', ico(0, [16, 24, 32, 48, 64, 128, 256]))
write('windows/kubiko.rc', '1 ICON "kubiko.ico"\n')
if os.environ.get('WINDRES'):
    subprocess.run([os.environ['WINDRES'], '--target=pe-x86-64', 'kubiko.rc', '-O', 'coff', '-o', 'icon.o'],
                   cwd=ROOT / 'windows', check=True)

# Android shows the middle 72 of 108 units, cut to the launcher's shape: with
# one extra cell on each side that is exactly the desktop picture.
HEAD = '<?xml version="1.0" encoding="utf-8"?>\n'
styles = ''
for i, theme in enumerate(THEMES):
    for name, image in (('background', board(theme, 1).convert('RGB')), ('foreground', piece(theme, 1))):
        write(f'android/res/drawable-nodpi/icon{i}_{name}.webp',
              encoded(scaled(image, 432), 'WEBP', quality=90, method=6))
    write(f'android/res/mipmap-anydpi-v26/icon{i}.xml', HEAD +
          '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
          f'    <background android:drawable="@drawable/icon{i}_background" />\n'
          f'    <foreground android:drawable="@drawable/icon{i}_foreground" />\n</adaptive-icon>\n')
    styles += (f'    <style name="Start{i}" parent="@android:style/Theme.NoTitleBar.Fullscreen">\n'
               f'        <item name="android:windowSplashScreenBackground">{theme[0]}</item>\n'
               f'        <item name="android:windowSplashScreenAnimatedIcon">@mipmap/icon{i}</item>\n    </style>\n')
# The system's own start screen, Android 12 and later.
write('android/res/values-v31/styles.xml', HEAD + '<resources>\n' + styles + '</resources>\n')
