# Audio Player

```tsx
import { AudioPlayer } from "@zonsh/ui";

const FILES = `${import.meta.env.BASE_URL}files`;

/** The eclipse clip's score, as 120 peaks: computed once with `audioPeaks` and kept with the file. */
const SCORE_PEAKS = [
  0.04, 0.08, 0.11, 0.12, 0.11, 0.11, 0.12, 0.13, 0.17, 0.2, 0.21, 0.22, 0.22, 0.21, 0.21, 0.22, 0.23, 0.24,
  0.24, 0.25, 0.26, 0.28, 0.28, 0.28, 0.25, 0.21, 0.17, 0.16, 0.19, 0.28, 0.34, 0.38, 0.4, 0.4, 0.39, 0.36,
  0.31, 0.24, 0.18, 0.16, 0.17, 0.26, 1, 0.76, 0.66, 0.54, 0.46, 0.45, 0.43, 0.37, 0.33, 0.34, 0.32, 0.31,
  0.28, 0.3, 0.31, 0.28, 0.23, 0.18, 0.18, 0.21, 0.32, 0.42, 0.5, 0.53, 0.55, 0.53, 0.49, 0.4, 0.31, 0.21,
  0.15, 0.16, 0.19, 0.23, 0.27, 0.36, 0.54, 0.52, 0.47, 0.43, 0.43, 0.39, 0.39, 0.36, 0.36, 0.45, 0.33, 0.3,
  0.27, 0.22, 0.16, 0.13, 0.14, 0.2, 0.26, 0.32, 0.36, 0.39, 0.39, 0.38, 0.35, 0.28, 0.2, 0.14, 0.12, 0.12,
  0.14, 0.14, 0.13, 0.12, 0.11, 0.08, 0.07, 0.06, 0.05, 0.03, 0.02, 0.01,
];

export function Basic() {
  return (
    <div className="w-full max-w-md">
      <AudioPlayer
        src={`${FILES}/eclipse-score.m4a`}
        title="Totality"
        artist="Score for the eclipse short"
        artwork={`${FILES}/eclipse-poster.jpg`}
        peaks={SCORE_PEAKS}
      />
    </div>
  );
}
```

The browser's `<audio>` with its controls in the zon material — a sibling of the `VideoPlayer`. The waveform is the scrubber: 2px bars, played in foreground ink, the rest muted. Hovering shows the time under the pointer; a click jumps, a drag scrubs. A round raised play button anchors it, times sit at the waveform's ends in mono, and speed ("1×") and volume stay quiet.

## Usage

```tsx
import { AudioPlayer } from "@zonsh/ui";

<AudioPlayer
  src={[
    { src: "/media/lecture-4.webm", type: "audio/webm; codecs=opus" },
    { src: "/media/lecture-4.m4a", type: "audio/mp4" },
  ]}
  title="Lecture 4 — Orbits, recap"
  artist="Mon 6 Oct"
  peaks={lecture.peaks}
/>;
```

The props you'll reach for: `src`, `title`, `peaks`.

## When to use

- **`AudioPlayer`** for audio people listen to on purpose: a voice note, a lecture, a podcast, a track.
- **`variant="card"`** (default) for one recording on its own.
- **`layout="row"`** for a list of recordings, one per row under hairlines.
- **`layout="note"`** for a voice message inside a chat `Message`.
- **`variant="plain"`** without a surface: in a dialog, a sheet or on the Lightbox. **`variant="region"`** for a square surface, part of the page.
- **`VideoPlayer`** for anything with a picture. A sound with a still image is audio: give the image as `artwork`.
- Interface sounds: a plain `<audio>` without controls, played from your own button. A player asks people to do something.

## Examples

### Without peaks

Without `peaks` the waveform is a regular pattern made from the URL — stable per file, plainly not the sound. Pass real peaks where the shape helps people find their place, or `peaks="auto"` to decode the file in the browser once on screen.

```tsx
import { AudioPlayer } from "@zonsh/ui";

// FILES: as in the first example on this page that uses them.

export function Placeholder() {
  return (
    <div className="w-full max-w-md">
      {/* No peaks: a quiet pattern made from the URL stands in for the waveform. */}
      <AudioPlayer src={`${FILES}/eclipse-chimes.m4a`} title="Voice note from Jonas" artist="Today, 09:41" />
    </div>
  );
}
```

### List

One line each; under 384px the waveform steps out. `preload="none"` loads nothing until played, and `duration` shows the length meanwhile. Playing one pauses the one before.

```tsx
import { AudioPlayer } from "@zonsh/ui";

// FILES, SCORE_PEAKS: as in the first example on this page that uses them.

const RECORDINGS = [
  {
    id: "orbits",
    title: "Lecture 4 — Orbits, recap",
    date: "Mon 6 Oct",
    file: "eclipse-score.m4a",
    peaks: SCORE_PEAKS,
  },
  { id: "shadow", title: "Office hours: the Moon's shadow", date: "Wed 8 Oct", file: "eclipse-chimes.m4a" },
  { id: "lab", title: "Lab notes, pinhole projector", date: "Thu 9 Oct", file: "eclipse-score.m4a" },
];

export function List() {
  return (
    <ul className="w-full max-w-2xl divide-y divide-border/60 border-y border-border/60">
      {RECORDINGS.map((r) => (
        <li key={r.id} className="py-2.5">
          <AudioPlayer
            layout="row"
            src={`${FILES}/${r.file}`}
            title={r.title}
            artist={r.date}
            peaks={r.peaks}
            // Nothing loads until it's played; the length is known from the list.
            preload="none"
            duration={12}
          />
        </li>
      ))}
    </ul>
  );
}
```

### Voice note

The smallest: at most 384px wide, no surface, for a message card or an assistant's reply.

```tsx
import { AudioPlayer, Message, MessageContent, MessageText } from "@zonsh/ui";

// FILES, SCORE_PEAKS: as in the first example on this page that uses them.

export function VoiceNote() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-6">
      <Message from="user">
        <MessageContent>
          {/* The user's card holds it: a voice note has no surface of its own. */}
          <MessageText className="[--card-padding:6px_10px_6px_6px]">
            <AudioPlayer layout="note" src={`${FILES}/eclipse-chimes.m4a`} aria-label="Voice note" />
          </MessageText>
        </MessageContent>
      </Message>
      <Message from="assistant">
        <MessageContent>
          <MessageText>Here is the score for the eclipse short, as a preview:</MessageText>
          <AudioPlayer
            layout="note"
            src={`${FILES}/eclipse-score.m4a`}
            peaks={SCORE_PEAKS}
            aria-label="Score preview"
          />
        </MessageContent>
      </Message>
    </div>
  );
}
```

## Props

| Prop                             | Type                                                                                                | Default                                |
| -------------------------------- | --------------------------------------------------------------------------------------------------- | -------------------------------------- |
| `src`                            | `string \| { src, type? }[]`: one URL, or encodings in order                                        | —                                      |
| `title`                          | `string`: shown in Licht Sans, and the player's accessible name                                     | —                                      |
| `artist`                         | `string`: a muted line under the title — who, or when                                               | —                                      |
| `artwork`                        | `string`: a square image beside the title                                                           | —                                      |
| `peaks`                          | `number[] \| "auto"`: from 0 to 1, or decoded in the browser once on screen                         | a pattern from the URL                 |
| `duration`                       | `number`: seconds, shown until the file's own length is known                                       | —                                      |
| `variant`                        | `"card" \| "region" \| "plain"`: the surface                                                      | `"card"`; `"plain"` in a row or a note |
| `layout`                         | `"default" \| "row" \| "note"`                                                                      | `"default"`                            |
| `size`                           | `"default" \| "sm"`: the play button a step smaller                                                 | `"default"`                            |
| `autoPlay`                       | `boolean`                                                                                           | `false`                                |
| `loop`                           | `boolean`                                                                                           | `false`                                |
| `preload`                        | `"none" \| "metadata" \| "auto"`                                                                    | `"metadata"`                           |
| `volumeStorageKey`               | `string`: keeps the listener's volume and mute in localStorage under this key                       | —                                      |
| `pauseOthers`                    | `boolean`: starting it with sound pauses the other players with sound                               | `true`                                 |
| `speeds`                         | `number[] \| false`: the speed menu                                                                 | `[0.5, 0.75, 1, 1.25, 1.5, 2]`         |
| `onPlay` / `onPause` / `onEnded` | `() => void`                                                                                        | —                                      |
| `onTimeUpdate`                   | `(seconds: number) => void`: as the playhead moves                                                  | —                                      |
| `audioRef`                       | `Ref<HTMLAudioElement>`: the element, for anything else                                             | —                                      |
| `labels`                         | `Partial<AudioPlayerMessages>`: the player's words, over a LocaleProvider's                         | English                                |

Other props go to the root `div`; an `aria-label` there names a player without a title. Data attributes: `data-size`, `data-variant`, `data-layout`, `data-playing` while playing, `data-ready` once the length is known. The waveform sets `--audio-progress` (0 to 1) on the root as it plays, for anything of yours that should follow it, and has `data-placeholder` while it draws the pattern.

## Brand rules

- **Do** title a recording by what it is ("Lecture 4 — Orbits, recap"), with a date or speaker as `artist`.
- **Do** compute peaks once and store them; never decode a file on every page view.
- **Don't** colour the waveform or the play button: played is foreground ink, the rest muted, as on every slider.
- **Don't** present the placeholder as the sound; where the shape matters, give real `peaks`.
- **Don't** autoplay; let people press play.
- **Don't** put the card in a card: use `layout="row"` in a list, `layout="note"` in a message, `variant="plain"` in a dialog.

## Another language

The words come from a LocaleProvider's `audioPlayer` messages (German ships in `@zonsh/ui/messages/de`); `labels` replaces any of them for one player. Lengths of time are functions, so each language says them its own way.

## Accessibility

- The player is a group named by its `title` (with the `artist`) or `aria-label`, and takes focus, so the shortcuts work after a click on it; tabbed to, it shows the focus ring.
- Play's name says what it does now ("Play", "Pause", "Play again"); mute says "Mute" or "Unmute"; the speed menu names its rate ("Speed, 1.5×").
- The waveform is a native range input named "Seek" that reads its value in words: "42 seconds of 3 minutes 15 seconds". The bars are for the eye only; with keyboard focus a ring goes round them and the playhead line shows.
- The timeline runs left to right on right-to-left pages too.
- A file that can't play says so in words and disables play.
- In forced colours, the played part takes the system highlight.
- Only the playhead moves (position, not motion); decoded peaks grow from the pattern, which reduced motion turns off.
- The volume button opens a popover with mute and the slider; on touch screens, where the device's buttons set volume, it isn't shown. `M` mutes from the keyboard.

### Keyboard

With focus anywhere in the player:

| Keys           | Action                    |
| -------------- | ------------------------- |
| `Space` / `K`  | Play or pause             |
| `←` / `→`      | Back or forward 5 seconds |
| `↑` / `↓`      | Volume up or down         |
| `Home` / `End` | To the start or the end   |
| `M`            | Mute or unmute            |

A control that was clicked rather than tabbed to hands its keys to the player: `Space` then plays or pauses instead of pressing it again. On the scrubber and the volume, the arrows, `Home` and `End` are the slider's; on the scrubber the arrows step five seconds and Page Up/Down ten.

---

- Import: `import { AudioPlayer, audioPeaks } from "@zonsh/ui"`
- Source: `packages/ui/src/components/audio-player.tsx`
