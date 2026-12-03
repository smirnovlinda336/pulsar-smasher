<h1 align="center">Pulsar Smasher - Real-Time Audio Compressor Plugin on Windows 10/11</h1>

<p align="center"><i>Pulsar Smasher is a compression plugin for Windows audio workstations, built around stacked serial stages and a parallel wet/dry blend. Mixing and mastering engineers reach for it when a single compressor is not enough to shape dynamics with control.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Pulsar Smasher on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://smirnovlinda336.github.io/pulsar-smasher/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Pulsar Smasher

Pulsar Smasher is a real-time audio compressor plugin for VST and VST3 hosts on Windows. It is made by Pulsar, a name familiar to people who collect character compressors, and it stands apart from single-stage designs by letting you stack several compression stages in series and blend the compressed signal against the dry one with a parallel mix control. A sidechain input and an output ceiling limiter round out the design, so gain control and peak safety live in one window.

The plugin was built for studio sessions where dynamics need deliberate sculpting: tracking rooms that want a controlled front end, mix buses that need glue without crushing transients, and mastering chains that call for gentle stage-by-stage reduction instead of one heavy move. It runs inside whatever DAW you already use on Windows, loads as an insert or on an auxiliary, and stores its state with the project file so settings travel with the session.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Host | VST3 or VST 2.4 compatible DAW | VST3 host with sidechain support |
| Storage | 200 MB free | 500 MB free on an SSD |
| Audio | Any Windows-compatible interface | Interface with a loopback or spare input for sidechain |

## What It Does

* Compresses incoming audio in real time with adjustable threshold, ratio, attack, and release.
* Chains multiple compressor stages in series so each stage handles a smaller share of gain reduction.
* Blends the compressed signal against the untouched dry signal with a parallel wet/dry control.
* Accepts a sidechain input so gain reduction can follow another track, such as a kick or a vocal.
* Limits the output to a ceiling value so peaks cannot clip the next stage in the chain.
* Reports gain reduction visually per stage so you can see where the work is happening.
* Saves and recalls presets and full plugin state inside the DAW project.

## Why It's Useful

When a single compressor has to do all the work, it either moves too little to matter or moves so hard that transients flatten and the track loses life. Stacking two or three gentler stages spreads the reduction out, and each stage can be tuned for a different job: one catching peaks, another adding density. That is the situation Pulsar Smasher was designed for, and it makes dense mixes and busy drum buses easier to tame without the pump that a single aggressive ratio brings.

The parallel blend earns its keep on vocals and drum rooms. You keep the weight and attack of the dry signal while pulling in the compressed version underneath for body and sustain, and you do that with one knob instead of building an aux send and a duplicate track. Anyone who has set up a parallel compression bus by hand knows how much routing that saves.

The sidechain input handles the classic ducking cases. A bass can make room for a kick, or a pad can step back when the vocal enters, and the ceiling limiter at the output keeps those moves from pushing peaks past zero. For mastering work, the stage-by-stage approach lets you apply a little reduction at two or three points in the chain rather than one large grab, which usually sounds cleaner.

## Getting Started

1. Run the Pulsar Smasher installer and let it place the VST3 and VST builds in the standard Windows plugin folders.
2. Open your DAW and rescan plugins, then insert Pulsar Smasher on the track or bus you want to control.
3. Set the first stage to a moderate ratio, around 2:1 to 4:1, and lower the threshold until gain reduction meters start moving.
4. Add a second stage if you need more control, and set the wet/dry blend partway toward dry to keep some of the original signal.
5. If you want sidechain ducking, enable the sidechain input in your host and route the trigger track to it.
6. Watch the output ceiling meter while playing the loudest part of the song, and confirm peaks stay under the limit you set.

## Common Tasks

**Glue a drum bus.** Insert Pulsar Smasher on the drum bus, set a low ratio on the first stage with a slow attack, and add a second stage with a faster attack to catch stray hits. Pull the wet/dry blend back a little so the kick keeps its punch.

**Duck a bass under the kick.** Open the plugin on the bass track, enable the sidechain input, and select the kick track as the trigger in your DAW's sidechain routing. Set a fast attack, a release near the kick tempo, and dial the threshold until the bass dips on each hit.

**Add parallel vocal compression.** Put Pulsar Smasher on the lead vocal, push the ratio and threshold for firm reduction, then move the wet/dry blend toward dry until the compressed layer sits under the original. Adjust the output ceiling so the loudest phrase does not exceed your target level.

**Apply gentle mastering reduction.** Load the plugin on the master bus, set each of two or three stages to a light ratio, and take only a decibel or two from each. Check the gain reduction meter on each stage and let the output limiter handle the final peaks.

## FAQ

### Does Pulsar Smasher work as a VST2 plugin?

Yes. The installer places both VST3 and VST 2.4 builds, so older hosts that only scan VST2 folders can still load it.

### Can I use the sidechain input without a second audio interface?

Yes, as long as your DAW supports internal sidechain routing. You route another track to the plugin's sidechain bus inside the host, and no extra hardware input is needed.

### How many compressor stages can I run at once?

The plugin gives you a fixed set of serial stages in its interface, and each stage has its own controls. You can leave unused stages bypassed or neutral if you only need one or two.

### Is there latency when Pulsar Smasher is on a track?

The plugin reports its processing delay to the host, and most DAWs compensate automatically. If timing feels off during tracking, check that plugin delay compensation is enabled in your host's settings.

## Notes

Pulsar Smasher is a product of Pulsar. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH. All other product names belong to their respective owners.