"""Downloads the public clips of a part by digest and writes what to run, one line per run."""
import hashlib, json, os, sys, tomllib, urllib.request
part, folder = sys.argv[1], os.environ["SEIZURECHECK_FOOTAGE"]
listed = tomllib.load(open("docs/reference-set/real-footage.toml", "rb"))
media = listed["media"]
def get(urls, digest, path):
    for url in urls * 3:
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "curl/8"})
            data = urllib.request.urlopen(request, timeout=120).read()
        except Exception as error:
            print("retry", url, error, file=sys.stderr); continue
        if hashlib.sha3_256(data).hexdigest() == digest:
            open(path, "wb").write(data); return
        print("wrong digest", url, file=sys.stderr)
    sys.exit(f"cannot download {path}")
base = lambda file: [media["download"].format(commit=media["commit"], file=file)]
clips = []
if part == "small":
    get(base("manifest.json"), media["manifest_sha3_256"], "manifest.json")
    clips = [(c["file"].split("/")[-1], base(c["file"]), c["sha3_256"], []) for c in json.load(open("manifest.json"))["clips"]]
else:
    films = {"storm": ["Lightningstorm01.webm"], "tears": ["tears_of_steel_720p.mov"],
             "large": ["Lightningstorm01.webm", "Lightningblackout1.webm", "Arm-Stroboscope_RaumZeitPiraten.mp4", "DOD_100849516-720x406-800k.mp4", "tears_of_steel_720p.mov"]}[part]
    for c in listed["flashing"]:
        if c["file"] in films:
            runs = [f"--from {r['from']} --to {r['to']}" for r in c.get("time_ranges", []) if r.get("own_run")]
            clips.append((c["file"], [c["url"], *c.get("mirrors", [])], c["sha3_256"], runs))
    assert len(clips) == len(films)
    if part == "large":
        for group in listed["published"]:
            for c in group["clip"]:
                runs = [f"--screen {s['screen']} --distance {s['distance']}" for s in c.get("screens", [])]
                clips.append((c["file"], [c["url"]], c["sha3_256"], runs))
        assert len(clips) == 15, len(clips)
with open("trial/runs.txt", "w") as out:
    for name, urls, digest, runs in clips:
        get(urls, digest, f"{folder}/{name}")
        for options in ["", *runs]:
            print(name, "--threads 8", options, file=out)
print(open("trial/runs.txt").read())
