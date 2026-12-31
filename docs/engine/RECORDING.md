# Recording a video

F8 starts recording in both games (`kit`, your own worlds, and `oot`, the original), and F8 again
stops. A red dot and the time are in the corner meanwhile; they aren't in the video. Closing the window
ends the recording and saves it too.

The videos go in `out/recordings` (or `OOT_RECORD_DIR`), called after the world, or the original's
place, and a number.

- **Picture**: 2560x1440, 60 frames a second, whatever the window's size. It's the game's own picture,
  so the F2 text and the messages aren't in it. The F1 collision lines are, when they're on. The
  game's 4:3 frame has its black bars at the sides, as in a wide window. The window shows the middle
  of it meanwhile.
- **Sound**: what the game plays and nothing else on the computer, as it is before the computer's volume. With
  `--no-audio` the video has none.
- **Quality**: `OOT_RECORD_QUALITY` is `high`, `medium` (without it) or `small`. On a sample from the
  Gullet `medium` came to half the size of `high`, and `small` to about a quarter. They differ in how
  closely the picture is kept, not in its size or its frames a second. In PowerShell, before starting
  the game from the same window: `$env:OOT_RECORD_QUALITY = "small"`. For good:
  `setx OOT_RECORD_QUALITY small`, which windows opened afterwards see.
- **ffmpeg** has to be on the PATH. It encodes on an NVIDIA card, else on the processor.

When the game stutters, the video holds the picture for as long, and the sound stays with it. If
more than one frame in fifty was held, the message at the end says so.

## If the game is killed while recording

What's left is `<name>.part.mp4`, the picture, which plays as it is, and `<name>.part.pcm`, the sound.
To join them:

    ffmpeg -i "x 1.part.mp4" -f s16le -ar 32006 -ac 2 -i "x 1.part.pcm" -c:v copy -c:a aac -b:a 320k -ar 48000 "x 1.mp4"

## How it's made

`eng_app::record` (its opening comment says how the picture and the sound are kept together),
`eng_render::video` (the frames read back without waiting for them, already in the encoder's colours) and
`eng_audio::output::AudioOutput::listen` (the sound). `eng_app/tests/record.rs` records flashes and beeps
with a stall between them and checks them in the finished file; `kit_app/tests/record_cost.rs`, by hand,
measures what recording costs a frame.
