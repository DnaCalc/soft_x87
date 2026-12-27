"""Which maker's processor calculated these logarithms?

A program that uses the x87 for ln, as Excel for Windows does, gives results on Intel and on AMD that
sometimes differ in the last bit. If you have saved results, they can tell where they came from.

Download the .whl file for your system from https://github.com/DnaCalc/soft_x87/releases, then:

    pip install THE_FILE.whl
    python which_processor.py
"""
import soft_x87

# A number, and the logarithm that somebody saved for it.
SAVED = [
    (100.0, 4.605170185988092),
    (121.78, 4.802216138180428),
    (569.78, 6.345250321412687),
    (811.15, 6.6984529938564075),
]

votes = {"intel": 0, "amd": 0}
for x, saved in SAVED:
    answers = {maker: soft_x87.ln(x, maker) for maker in votes}
    fits = [maker for maker, answer in answers.items() if answer == saved]
    if len(fits) == 1:
        votes[fits[0]] += 1
    print(f"ln {x:<8} {saved!r:<20} {' or '.join(fits) or 'neither: another way of calculating'}")

print("Evidence:", ", ".join(f"{count} for {maker}" for maker, count in votes.items()))
