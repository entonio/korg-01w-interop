# Korg 01/W disk image and SysEx format comparison

## Scope

Read-only comparison of 25 raw `.01w.disk` disk images under `disks/` and 22 `.01w.syx` files under `sysex/`. The source experiments under `Gx01W/`, `korg01wfs/` and `V01w/` were also inspected.

No repository metadata exists under `Korg01W/`. The filesystem timestamps for disk images and SysEx files were not treated as evidence of when device state was last changed.

## Container formats

### Disk image

- Each `.01w.disk` file is a raw 720 KB DOS floppy image.
- The data is stored directly in 8-bit bytes.
- The image has fixed layout offsets for PCG and sequencer regions.
- The known layout records in the source experiments include:
  - PCG layout at `0x1e60`
  - sequence layout at `0x2060`
  - File-A PCG at `0x4800`
  - File-B PCG at `0x38400`
  - File-A sequencer region at `0x4a400`
  - File-B sequencer region at `0x7f200`
- Combinations occupy 128 bytes per slot.
- Programs occupy 172 bytes per slot.
- Song headers occupy 272 bytes per slot.
- Each PCG bank has 100 combination slots and 100 program slots.
- A disk image can also contain FAT/filesystem information, DOS sectors and unoccupied data outside the logical synth records.

### SysEx dump

- Every examined `.01w.syx` file contains one MIDI System Exclusive message.
- The first bytes are `F0 42 30 2B 50`; the final byte is `F7`.
- SysEx is:
  - wrapped with MIDI framing;
  - arranged around Korg dump protocol identifiers;
  - encoded so payload bytes remain within MIDI's 7-bit range.
- The observed files are between approximately 75 KB and 137 KB.
- The SysEx payload is not a byte-for-byte copy of the 720 KB disk image.
- One all-data dump may contain PCG, sequence and other logical sections that correspond to different parts of the disk layout.

## Byte comparison method

The byte comparison used the same 7-bit-to-8-bit SysEx convention used by the source experiments: seven data bytes plus a following MSB byte in groups of eight. The payload was decoded without changing the excluded SysEx header and terminator.

Exact comparisons were made against:

- known combination block sizes;
- known program block sizes;
- 272-byte disk song headers;
- 128-byte chunks sampled from the sequencer region.

This is a direct storage comparison, not hardware playback or event-sequence validation.

## Combination and programme matches

The layout entries were checked before the PCG comparison. Each of the 22 ordinary paired `.01w.disk`/`.01w.syx` examples registers File A only; the matching SysEx data also describes that A-side PCG state.

Combinations and programmes in the two PCG banks under File A were compared as fixed 128-byte and 172-byte blocks.

| Disk / SysEx pair | Matching combination blocks | Matching programme blocks | Total fixed blocks |
|---|---:|---:|---:|
| Espelho | 200 of 200 | 188 of 200 | 388 of 400 |
| 1991 | 200 of 200 | 188 of 200 | 388 of 400 |
| Synthetica | 200 of 200 | 188 of 200 | 388 of 400 |

No fixed combination or programme blocks under the separate File-B PCG offsets matched those dumps. This is consistent with the layout markers: these disks do not register File-B PCG state.

The 12 unmatched File-A fixed blocks in each pair indicate real state differences or dump coverage differences. The same result across all three pairs may reflect unchanged portions of the A-side banks or a shared decoding assumption, but it does not prove that every logical combination or programme matches.

The unmatched blocks could include:

- patches edited after the disk capture;
- patches edited after the SysEx capture;
- dump scope differences;
- unused or invalid blocks;
- Korg-specific encoding or dump-section assumptions not yet decoded.

## Sequencer song-header matches

Layout markers were checked first. For Espelho, 1991 and Synthetica, the disk sequence layout registers only File A. All ten 272-byte File-A song headers matched exactly after 7-bit payload decoding.

| Disk / SysEx pair | Exact song-header matches |
|---|---:|
| Espelho | 10 of 10 |
| 1991 | 10 of 10 |
| Synthetica | 10 of 10 |

The headers begin at decoded SysEx offset `61701` and are spaced 272 bytes apart.

Matching titles or headers do not prove that the song event data is identical. Header content and sequencer event content must be checked separately. Blank names and the factory-default name `New Song` are not evidence that a slot has no notes.

## Per-slot occupancy classification

The All Sequence Data dump format contains 17 two-byte data addresses for each song:

- 16 track addresses;
- one tempo-track address.

For each slot, occupancy is detected from those 17 addresses. The public `empty-song.syx` fixture establishes `2208` as the empty-song address sentinel.

The slot is:

- `present` if at least one address differs from `0`, `2208`, and the pattern-end address;
- `missing` if all 17 addresses are `0`, `2208`, or the pattern-end address.

Song title and `New Song` do not participate in the base address classification.

The 1991–1996 captures show a strong repeated pattern: slot 0 is empty, and slot 9 is also likely empty for 1991, 1992, 1993, 1995 and 1996. The inventory records those likely-empty corrections separately. 1994 slot 9 remains present.

Across the 220 paired SysEx song slots:

| Classification | Slots |
|---|---:|
| Present | 195 |
| Missing | 25 |

Across all active disk sequence slots:

| Classification | Slots |
|---|---:|
| Present | 205 |
| Missing | 55 |

## Sequencer event-data matches

The File-A sequencer data region was sampled in 128-byte chunks and checked for exact presence in the decoded SysEx payload.

| Disk / SysEx pair | Exact 128-byte chunk matches from 1,669 samples | Longest exact contiguous disk region |
|---|---:|---:|
| 1991 | 404 | 50,881 bytes |
| Espelho | 432 | 54,737 bytes |
| Synthetica | 28 | 2,926 bytes |

These chunk counts cover the File-A sequence region. The B sequence region was not counted because the layout does not register File-B sequence data in these examples.

These values support the user's recollection:

- Espelho and 1991 contain substantial shared sequencer material.
- Synthetica contains much less exact sequencer material.
- Synthetica may have been changed substantially since its corresponding captures were made.
- The exact differences do not prove which capture is newer.

## Device-state caveat

The disk and SysEx files are snapshots of device state, not necessarily snapshots made at the same moment.

A 01/W disk image can represent:

- saved PCG and sequence files;
- a later mix of edited patches and sequencer songs;
- an intentionally formatted or partial disk.

A SysEx dump can represent:

- all-data state;
- PCG-only state;
- sequence-only state;
- a later or earlier device state;
- an interrupted or exported subset of state.

Therefore, matching titles and containers do not establish complete snapshot equivalence.

## File-A and File-B layout verification

The disk layout markers do not consistently imply that both sides are present:

| Disk | PCG layout | Sequencer layout |
|---|---|---|
| 01–22 ordinary `.01w.disk` files | Exported side in both PCG slots | Exported side in File-A sequence slots |
| `40 Fabrica + A432.01w.disk` | File A and File B | File A and File B |
| `41 Formatada.01w.disk` | File A and File B | File A and File B |
| `42 Formatada.01w.disk` | File B in both PCG slots | No File-A or File-B sequence layout |

For `40 Fabrica + A432.01w.disk`, all ten A-side and all ten B-side song headers contain readable titles. `41 Formatada.01w.disk` also contains A-side and B-side song headers, although some slots appear placeholder-like. `42 Formatada.01w.disk` has no readable sequence headers.

This explains why an apparently large collection of disk/SysEx pairs shows an empty B sequencer. The ordinary captures are the two sides of 11 original disks saved as separate images. The identified pairings are:

| Original disk | File A image | File B image |
|---|---|---|
| Espelho | `01 Espelho.01w.disk` | `02 Versoes Espelho.01w.disk` |
| Interzona / FP 25 | `03 Interzona.01w.disk` | `04 FP 25.01w.disk` |
| PMA | `05 PMA - lado A.01w.disk` | `06 PMA - lado B.01w.disk` |
| Branco / Versoes BV | `07 Branco e Vermelho.01w.disk` | `08 Versoes BV.01w.disk` |
| 4A | `09 4A - lado A.01w.disk` | `10 4A - lado B.01w.disk` |
| 1991 / 1992 | `11 1991.01w.disk` | `12 1992.01w.disk` |
| 1993 / 1994 | `13 1993.01w.disk` | `14 1994.01w.disk` |
| 1995 / 1996 | `15 1995.01w.disk` | `16 1996.01w.disk` |
| Salice | `17 Salice - lado A.01w.disk` | `18 Salice - lado B.01w.disk` |
| Aion / Folk AS | `19 Aion - lado A.01w.disk` | `20 Folk AS.01w.disk` |
| Rosencrantz / Synthetica | `21 Rosencrantz P.01w.disk` | `22 Synthetica.01w.disk` |

For example, a disk originally labelled with A=1991 and B=1992 could be split into:

- `11 1991.01w.disk`: File A from the 1991 side, saved as File A;
- `12 1992.01w.disk`: File B from the 1992 side, saved again as File A.

The disk layout markers confirm that both resulting files contain only an A-side layout. Likewise, `PMA - lado A` and `PMA - lado B`, `4A - lado A` and `4A - lado B`, and `Salice - lado A` and `Salice - lado B` are separate exports rather than a single dual-side layout.

This is not evidence that the 01/W's B sequencer is always empty. It is evidence of how the source data was exported and split. The same layout split is confirmed by marker names, not inferred solely from title bytes.

## Conversion assessment

### Disk image to SysEx

Conversion is feasible for the sections known to be covered, but it is not direct byte copying.

Required steps:

1. Read and validate the disk layout markers.
2. Extract File-A and File-B PCG blocks.
3. Split PCG data into combinations and programmes.
4. Read File-A and File-B sequence layout markers.
5. Extract 272-byte song headers and song event payloads.
6. Determine which Korg SysEx dump section each record belongs to.
7. Apply the Korg dump payload structure and data sizes.
8. Pack 8-bit payload bytes into MIDI 7-bit groups.
9. Add the appropriate `F0`, Korg identifier, dump parameters and `F7`.

A disk image cannot be reused as SysEx merely by adding framing.

### SysEx to disk image

Conversion is also feasible for decoded all-data dumps, with the same constraints.

Required steps:

1. Validate the SysEx manufacturer and model identifiers.
2. Remove MIDI framing and the `F7` terminator.
3. Decode 7-bit MIDI payload groups.
4. Split the payload into PCG and sequencer dump sections.
5. Insert combinations and programmes at the corresponding PCG offsets.
6. Insert song headers and event payload at the corresponding sequence offsets.
7. Construct or update File-A/File-B layout markers.
8. Create a valid 720 KB floppy layout.
9. Verify the result against a parser and, ideally, actual 01/W hardware or a compatible emulator.

The conversion should be lossless only for logical fields and dump coverage represented in both formats. DOS sectors, unused space and disk layout metadata may not exist in SysEx.

## Confidence and limits

Verified in this read-only comparison:

- raw container sizes and headers;
- fixed disk offsets used by the existing Python and Go parsers;
- 7-bit payload decoding;
- exact combination/programme block overlap;
- exact 272-byte song-header overlap;
- sequencer-region chunk overlap.

Not verified:

- complete Korg dump protocol definitions;
- every SysEx payload section;
- exact song event-block lengths;
- byte-for-byte round-trip conversion;
- playback or hardware behaviour;
- whether 01/W disk images and SysEx files represent the same capture moment.

## Conclusion

The formats contain the same broad classes of state: PCG combinations and programmes, sequence headers and sequencer event data. The underlying representations differ substantially:

- `.01w.disk` = raw floppy-layout storage;
- `.01w.syx` = MIDI transport plus encoded dump state.

Record-level conversion is well supported for combinations, programmes and song headers. A complete robust converter would need sequencer data-length rules, dump-section definitions and validation against known-good hardware state.

## Sources

- Local Korg 01/W source experiments under [Gx01W](/Users/a/Dropbox/Projectos/Korg01W/Gx01W), [korg01wfs](/Users/a/Dropbox/Projectos/Korg01W/korg01wfs), and [V01w](/Users/a/Dropbox/Projectos/Korg01W/V01w).
- Public decoder and real-capture fixtures: [symb1ant/korg-01w-wavestation-editor](https://github.com/symb1ant/korg-01w-wavestation-editor), especially [Song.swift](https://github.com/symb1ant/korg-01w-wavestation-editor/blob/main/Packages/Korg01WProtocol/Sources/Korg01WProtocol/Song.swift), [SequenceDump.swift](https://github.com/symb1ant/korg-01w-wavestation-editor/blob/main/Packages/Korg01WProtocol/Sources/Korg01WProtocol/SequenceDump.swift), [decode01w.py](https://github.com/symb1ant/korg-01w-wavestation-editor/blob/main/Tools/decode01w.py), and [empty-song.syx](https://github.com/symb1ant/korg-01w-wavestation-editor/blob/main/Fixtures/empty-song.syx). Accessed 2027-01-01.
