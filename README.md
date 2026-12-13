<h1 align="center">Flux Pure Compressor - Real-Time Dynamics Processing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Flux Pure Compressor - audio compressor plugin, peak reduction, dynamics processing, VST plugin, Windows mixing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Flux Pure Compressor on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://amakaya2322.github.io/flux-pure-compressor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Flux Pure Compressor

Flux Pure Compressor is a dynamics plugin from Flux:: that reduces peaks and smooths level inconsistencies in real time inside VST and VST3 host applications on Windows. It targets mixing and post-production sessions where consistent loudness matters.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Host | VST 2.4 or VST3 compatible DAW | 64-bit VST3 host with sidechain routing |
| Storage | 200 MB free space | 500 MB free space |
| Latency | Buffer 256 samples | Buffer 128 samples or lower |

## Recipes

### Recipe 1: Insert the compressor on a vocal track

Load Flux Pure Compressor into a DAW session to tame vocal peaks.

1. Open your mix session and select the vocal track.
2. Open the insert slot and choose Flux Pure Compressor from the VST3 list.
3. Set the threshold so gain reduction peaks around 3 to 5 dB on loud syllables.
4. Adjust attack so consonants stay intact and release so the level breathes with the phrase.

**Gotcha:** If the plugin does not appear after a rescan, confirm the 64-bit VST3 path is enabled in your DAW's plugin folders list.

### Recipe 2: Set up a sidechain duck for a bass line

Use an external key signal to duck bass under the kick.

1. Route the kick track to a sidechain send on the bass bus.
2. Insert Flux Pure Compressor on the bass bus and enable sidechain input in the plugin header.
3. Select the kick send as the key source and lower the threshold until gain reduction follows each kick.
4. Set a fast attack and a release matched to the kick tail.

**Gotcha:** Sidechain routing must be enabled in the host before the plugin sees the key signal, so set it up in the DAW first.

### Recipe 3: Smooth a spoken-word narration file

Even out level swings in a long voiceover recording.

1. Import the narration audio onto a mono track at 48 kHz.
2. Insert Flux Pure Compressor and set a low ratio around 2:1.
3. Pull the threshold down until quiet passages sit closer to loud ones, watching the gain reduction meter.
4. Use the output gain to restore the original peak level.

**Gotcha:** Very long release times can pump on breaths, so shorten release if you hear the level rise between sentences.

### Recipe 4: Compress a drum bus without killing transients
​
Control overall drum dynamics while keeping attack punch.

1. Route all drum tracks to a single bus and insert Flux Pure Compressor.
2. Set attack to a medium value so initial transients pass through.
3. Raise the ratio and lower the threshold until peaks are contained by 4 to 6 dB.
4. Compare bypassed and active states to confirm the kick still hits.

**Gotcha:** Stacking a fast compressor before this one can flatten transients beyond recovery, so check the chain order.

### Recipe 5: Save a session preset for a recurring mix

Store your compressor settings as a preset for repeated use.

1. Dial in threshold, ratio, attack, and release for the current source.
2. Open the preset menu in the plugin header and choose Save As.
3. Name the preset by source type, such as "Vocal Medium" or "Bass Duck".
4. Reload it on another track to verify the values restore correctly.

**Gotcha:** Presets that depend on a sidechain key will load silently without one, so re-arm the key input after recall.

### Recipe 6: Match loudness between two takes

Balance two recorded takes so edits do not jump in volume.

1. Place both takes on adjacent tracks and insert Flux Pure Compressor on each.
2. Apply the same preset to both instances.
3. Compare average levels using your DAW's loudness meter.
4. Trim output gain on the louder take until both read within 1 dB.

**Gotcha:** Identical settings do not guarantee identical loudness if input levels differ, so trim gain before the plugin, not after.

## FAQ

### Does Flux Pure Compressor support sidechain input in all hosts?
​
Sidechain support depends on the host exposing a key input to the plugin. VST3 hosts with sidechain routing show the key selector in the plugin header.

### Can I run multiple instances in one session?

Yes. Each insert is an independent instance with its own settings, so you can place it on several tracks or buses at once, subject to CPU headroom.

### What sample rates does the plugin handle?

Flux Pure Compressor follows the host session rate. Set your project sample rate before inserting the plugin so processing matches the session.

### How do I remove the plugin cleanly from a track?

Delete the insert from the DAW's insert slot rather than bypassing it. Bypass leaves the plugin loaded and still consuming CPU.

## Notes

Flux Pure Compressor is a product of Flux::. Windows, VST, and VST3 are trademarks of their respective owners. Plugin behavior and menu labels may differ between versions and host applications.

<!-- m:ccbd944735 -->

