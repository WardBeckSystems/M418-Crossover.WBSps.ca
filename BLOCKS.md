# Block diagrams: Crossover.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M418 Crossover

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M418__input(["RECEIVER"])
    M418__rack{{"RACK ON"}}
    M418__pre[/"PRE GAIN AND DRIVE"\]
    M418__in{{"IN"}}
    M418__design[["TREE DESIGN"]]
    M418__filter1["WAY 1 FILTERS"]
    M418__gain1[/"WAY 1 GAIN"\]
    M418__delay1["WAY 1 DELAY"]
    M418__filter2["WAY 2 FILTERS"]
    M418__gain2[/"WAY 2 GAIN"\]
    M418__delay2["WAY 2 DELAY"]
    M418__filter3["WAY 3 FILTERS"]
    M418__gain3[/"WAY 3 GAIN"\]
    M418__delay3["WAY 3 DELAY"]
    M418__filter4["WAY 4 FILTERS"]
    M418__gain4[/"WAY 4 GAIN"\]
    M418__delay4["WAY 4 DELAY"]
    M418__filter5["WAY 5 FILTERS"]
    M418__gain5[/"WAY 5 GAIN"\]
    M418__delay5["WAY 5 DELAY"]
    M418__filter6["WAY 6 FILTERS"]
    M418__gain6[/"WAY 6 GAIN"\]
    M418__delay6["WAY 6 DELAY"]
    M418__post[/"DRIVE OUT AND TRIM"\]
    M418__output(["WAY FLOWS"])
    M418__input --> M418__rack
    M418__rack --> M418__pre
    M418__pre --> M418__in
    M418__design -.-> M418__filter1
    M418__design -.-> M418__filter2
    M418__design -.-> M418__filter3
    M418__design -.-> M418__filter4
    M418__design -.-> M418__filter5
    M418__design -.-> M418__filter6
    M418__in --> M418__filter1
    M418__filter1 --> M418__gain1
    M418__gain1 --> M418__delay1
    M418__delay1 --> M418__post
    M418__in --> M418__filter2
    M418__filter2 --> M418__gain2
    M418__gain2 --> M418__delay2
    M418__delay2 --> M418__post
    M418__in --> M418__filter3
    M418__filter3 --> M418__gain3
    M418__gain3 --> M418__delay3
    M418__delay3 --> M418__post
    M418__in --> M418__filter4
    M418__filter4 --> M418__gain4
    M418__gain4 --> M418__delay4
    M418__delay4 --> M418__post
    M418__in --> M418__filter5
    M418__filter5 --> M418__gain5
    M418__gain5 --> M418__delay5
    M418__delay5 --> M418__post
    M418__in --> M418__filter6
    M418__filter6 --> M418__gain6
    M418__gain6 --> M418__delay6
    M418__delay6 --> M418__post
    M418__post --> M418__output
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Rack out: every way is silent | `racks/m418/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m418/pre_gain_db` `racks/m418/pre_drive` |
| IN | switch | IN out: every way is silent (a full-range signal never reaches a tweeter) | `racks/m418/insert` |
| TREE DESIGN | control | 2 to 6 ways, LR or BW, 12 to 96 dB/octave, rising points F1 to F5 (20 Hz to 20 kHz), bilinear sections | `racks/m418/ways` `racks/m418/slope` `racks/m418/f1` `racks/m418/f2` `racks/m418/f3` `racks/m418/f4` `racks/m418/f5` |
| WAY 1 FILTERS | filter | Always present: LP1, AP2 up to AP(N-1) | – |
| WAY 1 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g1` `racks/m418/inv1` |
| WAY 1 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d1` |
| WAY 2 FILTERS | filter | Always present: HP1, LP2, AP3 up to AP(N-1) | – |
| WAY 2 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g2` `racks/m418/inv2` |
| WAY 2 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d2` |
| WAY 3 FILTERS | filter | Present when WAYS is 3 or more: HP1 HP2, LP3, AP4 and up | – |
| WAY 3 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g3` `racks/m418/inv3` |
| WAY 3 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d3` |
| WAY 4 FILTERS | filter | Present when WAYS is 4 or more: HP1 to HP3, LP4, AP5 | – |
| WAY 4 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g4` `racks/m418/inv4` |
| WAY 4 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d4` |
| WAY 5 FILTERS | filter | Present when WAYS is 5 or more: HP1 to HP4, LP5 | – |
| WAY 5 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g5` `racks/m418/inv5` |
| WAY 5 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d5` |
| WAY 6 FILTERS | filter | Present when WAYS is 6 or more: HP1 to HP5 (way 6 has no low pass) | – |
| WAY 6 GAIN | gain | -40 to +12 dB and polarity; an LR with odd half order also flips alternate ways | `racks/m418/g6` `racks/m418/inv6` |
| WAY 6 DELAY | delay | Ring per channel, 0 to 1000 ms, to the sample | `racks/m418/d6` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m418/out_drive` `racks/m418/out_db` |
| WAY FLOWS | output | One flow per way (wbs-xov); as a one-output insert the ways are summed to an all-pass | – |
