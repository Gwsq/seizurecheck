import subprocess
import numpy as np

HEIGHT, WIDTH, RATE = 18, 64, 25
row, column = np.mgrid[:HEIGHT, :WIDTH]
spots = (row < 12) & (column >= 10) & ((row * 7 + column * 3 + row * column) % 5 == 0)
ffmpeg = subprocess.Popen(
    ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "yuv420p",
     "-s", f"{WIDTH}x{HEIGHT}", "-r", str(RATE), "-i", "-", "-c:v", "libx264", "-qp", "0",
     "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
     "-color_range", "tv", "spots.mp4"], stdin=subprocess.PIPE)
for frame in range(82):
    y, cb, cr = (np.full((HEIGHT, WIDTH), value, np.uint8) for value in (115, 128, 128))
    cr[:2] = 140
    if 16 <= frame < 66:
        # Dark grey and red spots in turn, three frames each.
        y[spots], cb[spots], cr[spots] = [(60, 128, 128), (63, 102, 240)][(frame - 16) // 3 % 2]
    ffmpeg.stdin.write(y.tobytes() + cb[::2, ::2].tobytes() + cr[::2, ::2].tobytes())
ffmpeg.stdin.close()
ffmpeg.wait()
