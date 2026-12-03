<h1 align="center">Blackmagic Fusion Studio 19 - Node-Based VFX and Compositing on Windows 10/11</h1>

<p align="center"><i>Blackmagic Fusion Studio 19 is a node-based visual effects and compositing application from Blackmagic Design. It is built for VFX artists, motion graphics designers, and finishing editors who need to assemble shots, build particle simulations, and track footage inside a single Windows workspace.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Blackmagic Fusion Studio 19 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://paulbelyaev128.github.io/blackmagic-fusion-studio-19/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Blackmagic Fusion Studio 19

Blackmagic Fusion Studio 19 is a compositing and visual effects program built around a flowchart of connected nodes rather than a stack of layers. Blackmagic Design positions it as a standalone finishing tool separate from its DaVinci Resolve editing suite, although the same Fusion engine also ships inside Resolve. The node graph is the main difference from layer-based compositors: every operation is a node that receives images, masks, or 3D data and passes a result downstream, which keeps complex shots readable and easy to reroute.

The program was made for shot work that arrives as image sequences, movie files, or multi-channel EXR renders, and for building 3D particle and tracking setups that would be awkward in a timeline editor. On a Windows machine it usually sits between a modeling or rendering tool and a final delivery stage, either loaded as its own application or opened from the Fusion page in Resolve. Files move in and out as footage, EXR, or rendered sequences, so it coexists easily with editors, 3D packages, and grading tools on the same drive.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1809 or later) | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD, 2.0 GHz | Eight-core or higher, 3.0 GHz+ |
| RAM | 16 GB | 32 GB or more |
| GPU | 2 GB VRAM, OpenCL 1.2 or CUDA capable | 8 GB VRAM or more, recent NVIDIA or AMD card |
| Storage | 10 GB free for install and cache | SSD with 100 GB+ free for media and caches |
| Display | 1920x1080 | 2560x1440 or dual monitors |

## What It Does

* Composites image sequences, movie files, and EXR renders through a node graph where each operation is a separate connected node.
* Tracks footage with planar and point trackers so that masks, text, and effects stay locked to moving surfaces.
* Simulates 3D particle systems for smoke, sparks, debris, and other effects that can be rendered with depth of field and motion blur.
* Handles stereoscopic 3D setups by managing left and right eye streams and previewing them together.
* Renders shots through a GPU-accelerated engine and saves the result as stills, image sequences, or movie files.
* Creates and edits 3D scenes, lights, and camera moves inside the same comp without exporting to a separate 3D tool.
* Exposes every node parameter to keyframe animation and expressions so that repeated shot work can be automated.

## Why It's Useful

A shot often arrives as a folder of numbered EXR frames with several render passes layered together. A layer-based tool turns that into a tall stack that is hard to read once it passes a few dozen entries, while Fusion shows the same work as a graph you can trace visually. When a director asks for the glow to move before or after the grade, you reconnect one node instead of digging through a stack of blended layers.

Tracking is the other place it earns its keep. Pasting a sign or a screen replacement onto moving footage means the element has to follow perspective, not just position, and the planar tracker handles that in a few clicks. Without a proper tracker you end up hand-animating corners frame by frame, which is slow and almost always drifts.

Particle work is a third case. Fire, dust, and shattered glass are difficult to fake convincingly with layered images, and Fusion gives you a 3D particle system where emitters, forces, and collisions can all be tuned and re-rendered. Because rendering runs on the GPU, a preview that would take minutes on the CPU updates in seconds, which changes how many iterations you can afford before a deadline.

## Getting Started

1. Run the Fusion Studio 19 installer from Blackmagic Design, accept the license, and let it place the application in its default folder.
2. Open Fusion Studio from the Start menu and create a new composition from the startup dialog.
3. Open Preferences > Memory and Cache and point the cache location to an SSD with plenty of free space.
4. Drag a short clip or image sequence from Explorer into the node graph to create a Loader node, then connect a MediaOut node to the end of the chain.
5. Add a Blur node between them, adjust the blur size, and scrub the playhead to confirm the preview updates in the viewer.

## Common Tasks

**Composite a screen replacement.** Drop the plate into a Loader, attach a Planar Tracker, and solve the screen area. Feed the track into a Corner Pin or Merge node so the replacement image sticks to the surface as the camera moves.

**Build a particle burst.** Add a pEmitter and a pRender node, set the emitter region to a sphere, and tune the velocity and lifetime in the Inspector. Connect the pRender output into a Merge so the particles sit over the plate.

**Render a shot as EXR.** Select the MediaOut node, open the Render dialog from the toolbar, and choose EXR as the output format with the frame range you want. Point the output path at a fast drive and press Start Render.

**Preview a stereo comp.** Add a Stereo3D node near the start of the graph and load both eye streams into it. The viewer can then show the left eye, right eye, or an anaglyph preview without duplicating the comp.

## FAQ

### Does Fusion Studio 19 require a separate license from DaVinci Resolve?

Fusion Studio is sold as its own product with its own license, though the Fusion page inside DaVinci Resolve Studio shares the same engine. If you already own Resolve Studio you can do much of the same node work there; a standalone Fusion Studio license is for users who want the full application outside Resolve.

### Can Fusion Studio 19 open projects from earlier Fusion versions?

Yes, comps saved in earlier Fusion versions generally open in version 19 and can be saved upward. Very old projects may need small adjustments because some nodes have been renamed or replaced, but the graph structure is preserved.

### Does it work with footage from Blackmagic cameras?

It reads Blackmagic RAW and ProRes files directly, along with common formats such as EXR, DPX, TIFF, and QuickTime movies. You can drag a clip straight into the node graph and it appears as a Loader node with the correct color settings.

### Can I run Fusion Studio on a laptop without a discrete GPU?

It will launch and run on integrated graphics, but particle renders and heavy comps will be very slow. A machine with a dedicated NVIDIA or AMD card and at least 8 GB of VRAM is the practical floor for real shot work.

## Notes

Blackmagic Fusion Studio is a trademark of Blackmagic Design Pty Ltd. This page is an independent explainer and is not affiliated with or endorsed by Blackmagic Design. Product names and features belong to their respective owners.