# MIDI 2.0 profile: Crossover.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m418/align` | enum |
| `racks/m418/d1` | number |
| `racks/m418/d2` | number |
| `racks/m418/d3` | number |
| `racks/m418/d4` | number |
| `racks/m418/d5` | number |
| `racks/m418/d6` | number |
| `racks/m418/f1` | number |
| `racks/m418/f2` | number |
| `racks/m418/f3` | number |
| `racks/m418/f4` | number |
| `racks/m418/f5` | number |
| `racks/m418/g1` | number |
| `racks/m418/g2` | number |
| `racks/m418/g3` | number |
| `racks/m418/g4` | number |
| `racks/m418/g5` | number |
| `racks/m418/g6` | number |
| `racks/m418/insert` | bool |
| `racks/m418/inv1` | bool |
| `racks/m418/inv2` | bool |
| `racks/m418/inv3` | bool |
| `racks/m418/inv4` | bool |
| `racks/m418/inv5` | bool |
| `racks/m418/inv6` | bool |
| `racks/m418/on` | bool |
| `racks/m418/out_db` | number |
| `racks/m418/out_drive` | number |
| `racks/m418/pre_drive` | number |
| `racks/m418/pre_gain_db` | number |
| `racks/m418/slope` | number |
| `racks/m418/ways` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
