<h1 align="center">DMG Audio Limitless - Lookahead Peak Limiter for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat" alt="Release 2026"></p>

<p align="center"><i>DMG Audio Limitless - master bus limiter, lookahead peak control, loudness shaping, Windows VST3</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="DMG Audio Limitless on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Click to Install</h2>

<p align="center">
  <a href="https://cloudforge49.github.io/dmg-audio-limitless/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About DMG Audio Limitless

DMG Audio Limitless is a mastering limiter plugin from DMG Audio for Windows hosts, built around lookahead peak detection and dual-stage dynamics control. It shapes and constrains master bus level in VST2, VST3, AAX, and standalone-friendly formats without the usual clipper artifacts.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 150 MB free | 500 MB free |
| Host | VST2, VST3, or AAX plugin host | 64-bit VST3 host with sidechain support |

## Recipes

### Recipe 1: Set a Brickwall Ceiling at -1.0 dBTP

Constrain true peak output so downstream codecs do not clip.

1. Insert Limitless on the master bus and open the plugin window.
2. Click the Output Ceiling field and type -1.0.
3. Switch the ceiling mode from Sample to True Peak.
4. Loop the loudest chorus and watch the gain reduction meter hold steady.

**Gotcha:** True Peak mode adds oversampling latency, so re-check project delay compensation after switching.

### Recipe 2: Dial Lookahead for Transient Preservation

Trade latency for cleaner peaks on percussive material.

1. Open the Detection panel and locate the Lookahead control.
2. Start at 1 ms and A/B against bypass on a drum-heavy section.
3. Increase in 0.5 ms steps until kick transients stop smearing.
4. Save the setting as a preset via the preset menu.

**Gotcha:** Long lookahead values push reported latency up, which can break parallel processing if your host does not compensate.

### Recipe 3: Load a Factory Preset and Trim to Match

Get a usable starting point without building a chain from scratch.

1. Click the preset browser arrow next to the preset name.
2. Filter by category, then select a mastering preset such as a transparent bus setting.
3. Bypass and compare levels, then adjust the Input Gain trim.
4. Fine-tune Release so gain reduction recovers between phrases.

**Gotcha:** Presets ship with their own ceiling and mix values, so reset Output Ceiling before judging loudness.

### Recipe 4: Use Sidechain HPF to Stop Bass Pumping

Keep low-frequency energy from triggering excessive limiting.

1. Open the Sidechain section and enable the high-pass filter.
2. Set the HPF frequency near 80 Hz to start.
3. Raise to 120 Hz if kick and bass still duck the vocal.
4. Play the full mix and confirm gain reduction no longer pulses with the kick.

**Gotcha:** Pushing the sidechain HPF too high lets bass transients through uncontrolled, so watch true peak afterward.

### Recipe 5: Automate Gain Reduction for a Fade-Out

Ride limiting depth across a track ending.

1. Right-click the Input Gain control and choose host automation.
2. In your DAW, draw a curve that raises input gain over the final 16 bars.
3. Set the Release to a medium value so reduction tracks the automation smoothly.
4. Play back and confirm no ceiling overs appear in the meters.

**Gotcha:** Automation on input gain changes perceived loudness, so check the fade on both monitors and headphones.

### Recipe 6: Save and Recall a Mastering Chain Preset

Carry identical limiter settings between sessions.

1. Configure ceiling, lookahead, and sidechain as needed.
2. Open the preset menu and choose Save As.
3. Name the preset and store it in the user preset folder.
4. In a new session, load it from the preset browser and verify the ceiling value.

**Gotcha:** Presets saved in one plugin format (VST3) may not appear in another (VST2) because folders differ.

## FAQ

### Does Limitless report latency to the host?

Yes. Lookahead and oversampling introduce delay, and Limitless reports it so hosts with plugin delay compensation can align tracks.

### Can I use Limitless on individual tracks, not just the master?

It works on any insert, but the ceiling and lookahead design targets bus and master use. Track use needs shorter lookahead values.

### What is the difference between the Sample and True Peak ceiling modes?

Sample mode limits the discrete sample values, while True Peak mode uses oversampling to catch inter-sample peaks that appear after encoding.
​
### Does Limitless support mid-side processing?

Yes. The plugin offers channel link and mid-side controls so limiting depth can differ between center and stereo content.

## Notes

DMG Audio Limitless is a commercial plugin developed by DMG Audio. Windows, VST, VST3, and AAX are trademarks of their respective owners. Feature sets and preset locations may change between releases; consult the vendor documentation for the exact build you install.

<!-- m:6daabf4732 -->
