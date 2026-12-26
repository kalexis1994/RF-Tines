# RF-Tines

![RF-Tines instrument](package/branding/banner.png)

RF-Tines is a physically modelled tine electric piano for RackForge inspired by the Fender Rhodes Stage 73. A hammer strikes a metal tine and a pickup turns its motion into sound. A light touch brings out the bell-like tone. A firm strike brings out the bark.

## Install

RF-Tines is included in the RackForge Standard bundle. To install it separately, download `RF-Tines.rfplugin` and choose **Install plugin** in RackForge's **Plugin Manager**. [Download RF-Tines](https://github.com/kalexis1994/RF-Tines/releases/latest)

## Choose a piano

Open **RF-Tines** in PLAY and use the program selector to move between the eight factory voices.

| Program | What to play |
| --- | --- |
| **Felt Tips 1966** | Try gentle chords for a rounder, darker attack. |
| **Portable Bark 1972** | Play the same phrase at different velocities to hear the pickup respond to harder strikes. |
| **Console Bark 1973** | Turn on **Vibrato** for the console's stereo amplitude movement. |
| **Portable Chime 1980** | Try upper-register lines for a brighter, more bell-like sound. |
| **Tine Bass 1960** | Play bass lines in its E1–B3 range. |

## Play from a SMALL controller

The first page shows the piano and its active preamp. Turn the encoder to
select a dial and press it to edit. Panel switches between Passive (Volume,
Bass Boost) and Console (Volume, Bass, Treble). Next moves through Hammer,
Tonebar and Pickup. Console adds a stereo Vibrato page. The illustrations
show the settings rather than measured tine motion or audio levels.

Use Prog or Menu → Programs to browse the eight illustrated voices.
Confirm to load a voice. The status strip shows what you can play while
you browse.

The SMALL action guide offers Bell and a second row that follows the
preamp. Passive gives you amber Bass Boost stops and a pickup selector.
Console gives you violet depth stops and a Vibrato switch. Set a depth
and turn Vibrato on to hear the movement. Switching panels keeps both
sets of values. The second bank offers Hammer Hardness and Sustain.
Each action edits one parameter and leaves the current program loaded.

## Shape and save a voice

Use the panel's tone controls to fit the piano around other instruments. On programs with stereo tremolo, **Speed** sets how quickly it moves and **Intensity** sets how pronounced the movement is. **Volume** sets the output from the instrument.

A continuous sustain pedal sends MIDI CC 64 positions between 0 and 127. Partial pedal travel changes the damper pressure on released tines, letting you shorten their ring gradually or catch a fading note. A held key keeps its own damper clear.

In the program editor, try **Hammer Hardness** to change the attack and **Pickup Distance** to change how the tine's motion comes through. Save your own program to keep the adjustments. In **CONFIG** you can import or export saved voices as `.rftines` files.

## License

[License](LICENSE) · [Notices](package/NOTICE.md)
