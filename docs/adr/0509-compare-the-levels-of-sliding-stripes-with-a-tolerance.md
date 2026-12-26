---
status: accepted
date: 2026-12-26
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers]
---

# Compare the levels of sliding stripes with a tolerance

## Context and Problem Statement

[ADR 0455](0455-count-a-displayed-pulse-during-a-pan.md) counts the pulse of stripes that slide by
more than two samples a frame when the neighbouring stripes have the same level. It looked for them
two stripe widths away, which is one light and dark pair only where both are equally wide, and it
asked for exactly equal luminance. [Issue 1077](https://github.com/martinfrancois/seizurecheck/issues/1077)
shows the result: pulsing stripes on 30.6% of the frame fail in place and pass all rule sets when
they slide three pixels a frame, if they are 7 of 20 pixels wide, if widths of 10 and 9 pixels take
turns, or if the video is H.264 at CRF 18.

Which stripes are neighbours, and how much may their levels differ?

## Decision Drivers

* The same pulse must give the same verdict in place and while it slides, also in encoded video.
* A pan over steady stripes of different levels must pass. At 23 pixels a frame over a period of 20
  it shows the same path as a slide of three, on which the level goes up and down.
* A tolerance needs a reason that does not come from the clips it is meant to catch.
* The work for a pixel must not grow with the width of its stripe.

## Considered Options

* Half the critical difference, and no stripe in view with the earlier level
* Half the critical difference alone
* A tolerance per frame that a steady pan can't add up to a pulse
* A fixed number of code values

## Decision Outcome

Chosen option: "Half the critical difference, and no stripe in view with the earlier level",
because it keeps the pulse in every encoded clip tried except the weakest, and fails one of the 570
random pans that passed before.

The neighbours are found by the edges the scan has measured: from the end of the stripe across the
next one to the next of the same polarity. The stripe in the frame before is the nearest one of the
same polarity, less than half a period away, whose width differs by at most one sample.
Compression moves an edge by that much. Each level is the mean of up to eight samples inside the
stripe. Single samples do not work: at CRF 23 the samples inside one stripe differ by up to
37 cd/m2.

Two levels agree when they differ by less than half the critical difference, which is less than
10 cd/m2 in SDR. The rules count a change from a whole critical difference on. If each of two
stripes is within half of it, neither can be on the far side of a step.

ITU-R, Ofcom and ISO count a change in SDR only where the darker level is below 160 cd/m2. The
comparison of stripes leaves that limit out, because it asks which stripes belong together and not
whether a change counts. So all rule sets find the same neighbours. They have to, because NHK/JBA
follows the detector of ITU-R until the video has a change that only NHK/JBA counts.

The tolerance alone lets small differences add up. Where steady stripes differ by 8 cd/m2 from one
to the next, a pan shows a path that climbs by 20 cd/m2 in three frames and falls again. The
picture tells the two apart. In a pan the stripe that had the earlier level is still in view. In a
pulse all stripes have left that level. So a step back does not count while a stripe of the same
pattern on the same line differs from the current one by the critical difference toward the earlier
level.

The look goes to the end of the pattern on both sides. Shorter ones were tried. 15 stripes, half of
the 30 frames that 0.5 s has at 60 frames a second, hold for one period a frame only. Three stripes
for each frame since the last step follow a path that skips two of three stripes, but light that
rises and falls slowly along a fence still failed, because the stripe with the earlier level had
left the picture on one side and lay further away on the other. All stripes of a line see the same
others, so the line is walked once and not once per stripe.

A pan rarely moves by whole samples. At 22.2 pixels a frame the path moves by two samples in most
frames and by three in the others, so a whole way up or down can have moves of two only. One larger
move therefore marks the track, also a track that starts with this move, and only a marked track
needs the look.

The mark ends when the track starts again, or when its level steps in a frame in which both ends of
the stripe stay where they were, to the sample. It also ends when the stripe rests after the larger
move. The first frame without such a move compares the level with that of the last step. If they
differ by at most an eighth of the critical difference, the next step takes the mark away. Without
the change the track would have started again in that frame, at this level. Where the level is
exactly the same, both paths have the same state after the next step. Where it is not, they part,
and the change can lose a pulse that counted before, see the consequences. The mark takes two
bits of the frame number, so a track still costs 8 bytes a pixel. The highest frame number becomes
2^29 - 1, which is 51 days at 120 frames a second.

A larger move that ADR 0455 follows leaves no mark where the stripes are flat, so a path of such
moves counts as before. It needs exactly equal levels, stripes as wide as their gaps, and a move below half of that width.

Weaker forms were tried: dropping the mark at every step, dropping it where the ends moved by up to
one sample, starting a track without it, setting none where both neighbours have exactly the same
level, and leaving out the look for a step in such a frame. Each failed pans that pass without the
change.

### Consequences

* Good, because narrow stripes, stripes of two widths and encoded stripes keep their pulse.
* Good, because a stripe can slide by up to half a period. Before, more than half of it had to
  stay in place.
* Bad, because pulses that counted before are lost in three cases, each confirmed with whole
  programs. In the first, stripes slide at a middle level and then pulse around it, also after they
  have stopped: the track keeps the middle level, which is no step away from either end of the
  pulse. In the second, a dip beside steady stripes ends softly, for example at code 253 for one
  frame before 255: the level of the last step is then not the level of the stripe at rest, so the
  mark stays. In the third, each picture is shown twice and a dip comes right after a larger move.
  The tests that hold these cases fail with this rule.
* Bad, because a pulse is still missed where steady stripes of the same pattern have a level between
  its two ends, a whole step from both. A step up does not count while a stripe a step darker is in
  view, and a step down does not count while a stripe a step brighter is.
* Bad, because a pan over stripes whose light rises and falls slowly along the pattern can now fail
  at about two or three periods a frame. In all ten cases found, one cycle of the light is longer
  than the visible line. The likely reason is that the stripe with the earlier level has left the
  picture, so no look within one frame can find it.
* Bad, because stripes below seven samples are still followed only up to a shift of two. The level
  of a narrow stripe changes with where its soft edges fall between the samples.
* Bad, because neighbours that pulse in opposite phase still do not agree.
* Neutral, because a pan over steady stripes in groups of equal ones can still show a pulse from
  about two periods a frame on, where the stripes are as wide as their gaps. The next stripes have
  the same level there, and the path skips from group to group. ADR 0455 counts such a picture as a
  displayed pulse, and this stays as it was.

### Confirmation

Run `cargo test --locked -p seizurecheck-core --test pattern pulse::`. The `issue_1077_` tests hold
the pulses that must fail and the pans that must pass.

## Pros and Cons of the Options

### Half the critical difference, and no stripe in view with the earlier level

The tolerance decides which stripe is followed, and the second test decides whether its step back
counts.

* Good, because the two mistakes are kept apart: noise is a small difference between neighbours, a
  pan is a whole step between stripes that are in view together.
* Bad, because a step back needs a look at the stripes of its line. It runs only for stripes that
  slide by more than two samples at some time and then step back.

### Half the critical difference alone

Follow the stripe when both neighbours agree, and count every step back.

* Good, because it is shorter.
* Bad, because steady stripes of ten levels, 5 code values apart, fail at 23 pixels a frame and 15
  frames a second. They pass without the change.

### A tolerance per frame that a steady pan can't add up to a pulse

A path that goes up and down by the critical difference within the window has a frame in which it
changes by at least twice that over the frames of the window. Below this value no steady pan can
give a pulse.

* Good, because it can be proven for a pan of one period a frame.
* Bad, because it is 5.7 cd/m2 at 15 frames a second, 3.3 at 25 and 1.3 at 60. One code value near
  white is 1.9 cd/m2, so an encoded pulse would be lost.

### A fixed number of code values

Allow as many code values as encoders were seen to add.

* Good, because it follows the measurement directly.
* Bad, because the number holds for the clips measured, and one code value is a different step in
  each colour description.

## More Information

The spread of the levels was measured on the light stripes of the issue's pulsing clip, 1920 by 272
pixels, 42 frames, 10 of 20 and 7 of 20 pixels wide, encoded with x264 by FFmpeg 8 as 8-bit 4:2:0.
The values are differences in cd/m2 between the means of neighbouring light stripes. "Pan" is the
control of ADR 0455 at 23 pixels a frame, whose stripes differ on purpose.

| CRF | Pulse, half | Pulse, 99% | Pulse, largest | Pan, half |
| ---: | ---: | ---: | ---: | ---: |
| 8 | 0.0 and 0.3 | 1.5 and 2.4 | 3.2 and 3.9 | 20.7 |
| 18 | 0.7 and 0.8 | 4.5 and 5.6 | 6.4 and 9.7 | 20.5 |
| 23 | 1.0 and 1.6 | 6.3 and 9.9 | 11.3 and 17.6 | 19.4 |

The rule was tried on 291 generated clips of 30 frames, at 15, 25 and 30 frames a second, without
loss and in H.264 (CRF 8, 18 and 23), HEVC (CRF 23) and MPEG-2. In 99 of them stripes on 30.6% of
the frame pulse while they slide by two to seven pixels a frame. 19 of these failed before the
change. All 99 fail with it, two of them only under ITU-R and NHK/JBA.

The other 192 show pans over steady stripes of equal, stepped and random levels, soft edges, sine
waves, a single step, a pulse on half of the patch or neighbours in opposite phase. None of them
changes its verdict. Six of those fail with and without the change, because stripes that drift by
4.5 pixels a frame count as changing by themselves.

Another 1,499 clips show pans at random speeds from 2 to 70 pixels a frame over steady stripes, at
15 to 60 frames a second, 233 of them in H.264. 929 fail with and without the change, because so
fast a drift counts as changing by itself. Of the 570 that passed, one fails ITU-R with the change,
with 25.6% of the frame against the limit of 25%. Another one, a pan at 39.1 pixels a frame in
H.264, failed NHK/JBA before and now fails ITU-R as well.

Three more sets have a speed near one, two or three periods a frame, 40 frames each:

| Steady stripes | Clips | In H.264 | Passed before | Newly fail | Newly pass |
| --- | ---: | ---: | ---: | ---: | ---: |
| Period that is not a whole number of pixels | 960 | 140 | 590 | 0 | 8 |
| Groups of 2 to 20 equal stripes | 720 | 110 | 426 | 0 | 0 |
| Light that rises and falls along 1,720 pixels | 960 | 152 | 706 | 10 | 1 |

The condition set before this measurement was that no pan of these three sets newly fails, and at
most three of the 570 random ones. The last set misses it with 10 of 706, which is 1.4%. The other
sets meet it.

The ten have 26% to 35% of the frame. Their light repeats every 60 or 90 stripes, and 39 to 51
stripes are visible. Where a whole cycle fits on the line, none of 556 newly fails. Where it does
not, 10 of 150 do.

Pulses beside steady stripes were tried in 320 patterns whose stripes slide by 2 to 3 pixels a
frame, and in 204 patterns that slide by 2.1 to 2.5 pixels with dips of one to three frames between
two moves of three pixels. None of these pulses that failed before passes now. They cover the three
cases of lost pulses above barely or not at all.

| Pulses that fail | Lossless | CRF 18 | CRF 23 |
| --- | ---: | ---: | ---: |
| Beside steady stripes, 320, before | 133 | 89 | 133 |
| Beside steady stripes, 320, with the change | 233 | 220 | 254 |
| Short dips, 204, before | 119 | 100 | 105 |
| Short dips, 204, with the change | 174 | 164 | 168 |

The three cases of lost pulses were tried with 60 random patterns each, encoded in the same three
ways, 180 clips a row, with whole programs. "Pulse" counts clips with a changing pattern under at
least one rule set. The last two columns count clips in which at least one rule set changes its
verdict.

| Case | Pulse before | Pulse with the change | Fail becomes pass | Pass becomes fail |
| --- | ---: | ---: | ---: | ---: |
| Slide at a middle level, then a pulse around it | 98 | 125 | **22** | 9 |
| Dip beside steady stripes that ends softly | 37 | 128 | **3** | 40 |
| Dip beside steady stripes, each picture shown two or three times | 82 | 145 | **3** | 40 |

How strong the pulse must be depends on the encoder. The table gives the pulse as the light level's
way down from 200 cd/m2, for stripes that slide three pixels a frame, and the rule sets that fail.
The brackets hold what the same stripes give in place.

| Pulse | CRF 8 | CRF 18 | CRF 23 |
| ---: | --- | --- | --- |
| 44 cd/m2 | ITU-R, NHK/JBA (the same) | ITU-R, NHK/JBA (the same) | none (ITU-R, NHK/JBA) |
| 52 cd/m2 | all four (the same) | all four (the same) | ITU-R, NHK/JBA (the same) |
| 67 cd/m2 | all four (the same) | all four (the same) | all four (the same) |

Ofcom and ISO count a pulse only where the darker level is below 160 cd/m2, which 44 cd/m2 below
200 only just reaches. So a slide costs a verdict only for the weakest pulse at CRF 23.

The change costs work only where stripes slide. Instructions of a release build with all six rule
sets and one thread:

| Clip | Before | With the change |
| --- | ---: | ---: |
| Street pan of *Tears of Steel*, 1280 by 534 pixels, 31 frames | 39.70 billion | +0.37% |
| Recorded walk along a fence, 1920 by 1080 pixels, 60 frames | 184.30 billion | +0.07% |
| Stripes that slide and pulse, lossless, fail before and after | 122.26 billion | +13% |
| The same turned by 90 degrees | 127.61 billion | +26% |
| Steady stripes that slide, H.264, pass before and after | 123.74 billion | +17% |
| Stripes that slide and pulse, H.264, passed before | 156.86 billion | +23% |

The neighbours are compared once per stripe and line. Compared for each pixel, the last clip cost
128% more.

37 public clips, among them pans, credits, animation and storms, give the same report as before.
