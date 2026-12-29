# Video Player

```tsx
import { VideoPlayer } from "@zonsh/ui";

const FILES = `${import.meta.env.BASE_URL}files`;

/** The WebM and the MP4 of one file name. */
const encodings = (name: string) => [
  { src: `${FILES}/${name}.webm`, type: "video/webm" },
  { src: `${FILES}/${name}.mp4`, type: "video/mp4" },
];

const ECLIPSE = encodings("eclipse");

export function Basic() {
  return (
    // As large as the stage allows at 16:9 (the width or the height, whichever runs out first),
    // and never under 640px wide unless the stage is.
    <div className="[container-type:size] flex size-full min-h-80 items-center justify-center">
      <VideoPlayer
        className="w-[max(min(100cqw,calc(100cqh*16/9)),min(100cqw,40rem))]"
        src={ECLIPSE}
        poster={`${FILES}/eclipse-poster.jpg`}
        title="A total solar eclipse, drawn as two discs"
        tracks={[{ src: `${FILES}/eclipse.en.vtt`, label: "English", srcLang: "en", default: true }]}
      />
    </div>
  );
}
```

A player for video files on the browser's own `<video>`, letterboxed on black in a square frame (`variant="card"` makes it a 20px object). Before the first play: the poster and a round play button. Then a dark control bar floats over the picture in the menu material (play, mono time, a scrubber with the buffered range and a time under the pointer, volume, speed, subtitles, picture in picture, full screen; audio and quality with several versions) and steps back with the pointer while it plays, until movement, a key or focus. Play and pause flash large in the middle. Subtitles are drawn by the player in Licht Sans on a dark plate, above the controls.

## Usage

```tsx
import { VideoPlayer } from "@zonsh/ui";

<VideoPlayer
  src={[
    { src: "/media/walkthrough.webm", type: "video/webm" },
    { src: "/media/walkthrough.mp4", type: "video/mp4" },
  ]}
  poster="/media/walkthrough.jpg"
  title="Setting up your first project"
  tracks={[{ src: "/media/walkthrough.en.vtt", label: "English", srcLang: "en", default: true }]}
/>;
```

- `src` — one URL, or encodings in order of preference.
- `poster` — the image before the first play; always give one.
- `tracks` — WebVTT subtitle files (`default: true` turns one on).

## When to use

- A video watched on purpose: a walkthrough, a lesson, a talk. `layout="movie"` for a film, an episode or a lecture; `variant="card"` for a clip that stands alone in a grid.
- Ambient motion in a hero: an `AspectRatio` with a muted looping `<video>`, no player.
- YouTube or Vimeo: the host's embed. This plays files and streams the browser opens itself.

## Examples

### Movie

`layout="movie"` lays the controls on a dark fade, the title at the top in Licht. A row of 38px controls: play, ten seconds back and forward, volume and time on the left; episodes, subtitles, audio, quality, speed, picture in picture and full screen on the right. Beneath, a full-width timeline ends in the time left ("−18:56"). From a 768px frame the controls take the prominent size (46px buttons, larger icons, a thicker timeline).

`previews` shows a still above the time when hovering the timeline or dragging: a whole image, or a sprite-sheet tile with `x` and `y` (Jellyfin's trickplay, a WebVTT thumbnail track).

`segments` marks stretches to pass over (an intro, a recap). While one plays, a secondary button with its `label` sits above the controls at the right and jumps to its end; it stays for 15 seconds of playback while a lighter fill runs down (holding while paused). `onSkip` replaces the jump, for "Next episode" over the credits. `auto` skips unasked: `"now"` as playback runs into it (a jump into it shows the button instead, so the player never fights the viewer), `"countdown"` once a 10-second fill runs down; moving the playhead declines the countdown, leaving a plain skip.

For a full-screen player, `onBack` puts a back arrow before the title and `onNext` adds a next control after the skip buttons (named by `labels.next`). A track the browser can't read, such as Blu-ray PGS subtitles, brings its own `render`: while chosen it gets the `<video>` and a layer over the picture, under the controls, to draw into; the player calls what `render` returns to stop. ASS override tags (`{\fad(250,0)}`) and lines repeated by layered effects are dropped.

For a series, `seasons` adds an Episodes button: a list over the picture, a season at a time, opened at `currentEpisode` marked as playing. Each episode shows a still with progress watched, number, title, length and a line or two; choosing one calls `onEpisodeSelect`. With several seasons the season's name leads to the list of them. A season without `episodes` shows placeholder rows and calls `onSeasonOpen` to load them.

`versions` lists the same video in other languages or resolutions, each naming its `audio`, `quality` or both; a menu appears for whichever differs, and switching resumes at the same moment and play state. `qualityDetail` stands beside a quality in mono ("24 Mbit/s"). Audio and subtitles (with Off) share one button whose menu stays open while you set both. Here the audio column switches the clip's score and its chimes alone.

```tsx
import { VideoPlayer, type VideoEpisode, type VideoSeason } from "@zonsh/ui";
import { useState } from "react";

// FILES, encodings, ECLIPSE: as in the first example on this page that uses them.

/** The clip's stills: one every half second, in a 6 × 4 sheet of 320 × 180 tiles. */
const previews = (time: number) => {
  const index = Math.min(23, Math.max(0, Math.floor(time * 2)));
  return {
    src: `${FILES}/eclipse-previews.jpg`,
    width: 320,
    height: 180,
    x: (index % 6) * 320,
    y: Math.floor(index / 6) * 180,
  };
};

/** A short series around the clip, for the episode list: the clip is its second episode. */
const STILL = `${FILES}/eclipse-poster.jpg`;

const SEASON_ONE: VideoEpisode[] = [
  {
    id: "first-contact",
    number: 1,
    title: "First contact",
    description: "The Moon's edge touches the Sun, and the light starts to thin.",
    duration: "1 min",
    progress: 1,
    image: STILL,
  },
  {
    id: "totality",
    number: 2,
    title: "Totality",
    description: "The last bead of sunlight goes out, and the corona shows.",
    duration: "1 min",
    progress: 0.4,
    image: STILL,
  },
  {
    id: "diamond-ring",
    number: 3,
    title: "Diamond ring",
    description: "One point of the Sun breaks through, and the day comes back.",
    duration: "1 min",
    image: STILL,
  },
];

/** Fetched when the season is opened, the way an app would load it. */
const SEASON_TWO: VideoEpisode[] = [
  {
    id: "ring-of-fire",
    number: 1,
    title: "Ring of fire",
    description: "Too far away to cover the Sun, the Moon leaves a burning ring.",
    duration: "1 min",
    image: STILL,
  },
  {
    id: "crescents",
    number: 2,
    title: "Crescents",
    description: "Under the trees, every gap between the leaves throws a little crescent.",
    duration: "1 min",
    image: STILL,
  },
];

export function Movie() {
  const [episode, setEpisode] = useState("totality");
  const [secondSeason, setSecondSeason] = useState<VideoEpisode[]>();
  const seasons: VideoSeason[] = [
    { id: "1", label: "Season 1", episodes: SEASON_ONE },
    { id: "2", label: "Season 2", count: SEASON_TWO.length, episodes: secondSeason },
  ];
  return (
    <div className="[container-type:size] flex size-full min-h-80 items-center justify-center">
      <VideoPlayer
        layout="movie"
        className="w-[max(min(100cqw,calc(100cqh*16/9)),min(100cqw,40rem))]"
        title="Totality"
        poster={`${FILES}/eclipse-poster.jpg`}
        versions={[
          { audio: "Score", quality: "2160p", src: ECLIPSE },
          { audio: "Score", quality: "1080p", src: encodings("eclipse-1080p") },
          { audio: "Score", quality: "720p", src: encodings("eclipse-720p") },
          { audio: "Chimes only", quality: "2160p", src: encodings("eclipse-chimes") },
          { audio: "Chimes only", quality: "1080p", src: encodings("eclipse-chimes-1080p") },
          { audio: "Chimes only", quality: "720p", src: encodings("eclipse-chimes-720p") },
        ]}
        tracks={[
          { src: `${FILES}/eclipse.en.vtt`, label: "English", srcLang: "en", default: true },
          { src: `${FILES}/eclipse.de.vtt`, label: "Deutsch", srcLang: "de" },
        ]}
        previews={previews}
        segments={[{ start: 0, end: 5.5, label: "Skip to totality" }]}
        seasons={seasons}
        currentEpisode={episode}
        onSeasonOpen={() => setTimeout(() => setSecondSeason(SEASON_TWO), 800)}
        onEpisodeSelect={setEpisode}
      />
    </div>
  );
}
```

### Narrow

Below 448px the scrubber takes its own row above the buttons, the volume slider folds into the mute button, and picture in picture steps out. Subtitles sit above both rows.

The movie layout keeps one row, adding lesser buttons as room allows: play, mute, subtitles and full screen always; episodes from 256px; skip buttons, quality and picture in picture from 448px; speed from 512px; the time from 576px (before that, at the timeline's start); the volume slider from 616px.

Below 576px (an upright phone) title, middle button, subtitle and skip stack instead of overlapping: the skip goes small at the right above the controls, the subtitle above it, and the middle play button gives way (play stays in the bar). A showing subtitle moves the title aside and keeps clear of the back arrow. On a wider frame the subtitle shares the skip's row, narrowed to stay centred.

```tsx
import { VideoPlayer } from "@zonsh/ui";

// FILES, encodings, ECLIPSE: as in the first example on this page that uses them.

export function Narrow() {
  return (
    <div className="w-full max-w-xs">
      <VideoPlayer
        src={ECLIPSE}
        poster={`${FILES}/eclipse-poster.jpg`}
        title="A total solar eclipse, drawn as two discs"
      />
    </div>
  );
}
```

### Minimal

`speeds={false}` and `pictureInPicture={false}` take those controls out; `aspectRatio` sets the frame.

```tsx
import { VideoPlayer } from "@zonsh/ui";

// FILES, encodings, ECLIPSE: as in the first example on this page that uses them.

export function Minimal() {
  return (
    <div className="w-full max-w-md">
      <VideoPlayer
        src={ECLIPSE}
        poster={`${FILES}/eclipse-poster.jpg`}
        title="Course preview: how an eclipse lines up"
        aspectRatio={4 / 3}
        speeds={false}
        pictureInPicture={false}
      />
    </div>
  );
}
```

## Touch

A tap starts the first play; after that a tap shows or hides the controls, with play and pause in the middle. A double tap on the left or right third jumps 10 seconds back or ahead, and more taps add to it; in the middle it does nothing.

Every asked-for jump shows its total briefly on its side; jumps the same way within a second add up (+10 s, +20 s).

## Another title in the same player

Change the sources (`versions` or `src`), `tracks`, `startTime` and `currentEpisode` together and the next title plays in place, keeping full screen, picture in picture, volume and focus, from `startTime` with its `defaultAudio`, `defaultQuality` and subtitle choice. Set `loading` while it is prepared.

Changing `defaultQuality` (or `defaultAudio`) mid-title switches as the menu does, without calling `onQualityChange`: a watch party moving everyone to 1080p, or stepping down when the picture stalls. The viewer's own pick stays until the prop changes again.

## Several players on a page

Starting a player with sound (or unmuting a playing one) pauses the others playing with sound. Muted players and ones at volume 0 play on, so quiet clips in a grid never stop. `pauseOthers={false}` opts a player out (a second camera, a commentary) both ways.

## Remembered volume

`volumeStorageKey` keeps the viewer's volume and mute in localStorage; players sharing a key share a level.

- The value is JSON, `{"volume":0.8,"muted":false}` with volume 0 to 1. Anything else is ignored and replaced at the viewer's next change.
- Read after mount, so server and first render agree.
- A stored value never unmutes a `muted` or `autoPlay` player: it takes the level and stays muted until the viewer unmutes.
- Only the viewer's own changes are kept; unusable storage leaves the defaults.

## Where the player can't draw

iOS full screen, picture in picture and AirPlay show the bare video; there the chosen text subtitles are drawn by the browser in the system's caption style, and tracks with their own `render` can't follow. Where Safari finds an AirPlay screen nearby, an AirPlay button appears.

## Errors

A slow subtitle file never holds the picture back: the video plays, a note says the subtitles are coming, and they join once loaded; a server error is retried a few times, a 404 let go at once with its note. A stream that stops (an error, or a 15-second stall) reloads from where it stopped after 1, 3, 8 and 15 seconds, with the spinner; the error shows only when the last try fails. It keeps the title bar and back arrow and offers _Try again_ and, with versions, the next quality. Of several encodings in `src`, one that can't play hands over to the next.

## Without a length

A live stream or a recording without a length (a MediaRecorder WebM): the timeline rests, total and time left stay out, the arrows, `J` and `L` step as far as the browser can seek, and `End` and `0`–`9` wait for a length.

## Keyboard

With focus anywhere in the player (with `pageShortcuts`, also while nothing on the page has focus):

| Keys           | Action                     |
| -------------- | -------------------------- |
| `Space` / `K`  | Play or pause              |
| `←` / `→`      | Back or forward 5 seconds  |
| `J` / `L`      | Back or forward 10 seconds |
| `↑` / `↓`      | Volume up or down          |
| `Home` / `End` | To the start or the end    |
| `0`–`9`        | To that tenth of the video |
| `M`            | Mute or unmute             |
| `C`            | Subtitles on or off        |
| `F`            | Full screen                |

A control that was clicked rather than tabbed to hands its keys to the player: `Space` then plays or pauses instead of pressing it again.

`↑` unmutes. `↓` on a muted player keeps it muted and lowers the level it comes back at.

On the scrubber the arrows step 5 seconds and Page Up/Down 10, without holding the video. On the scrubber and volume, `Space` and digits still work the player; arrows, `Home` and `End` are the slider's.

## Scrubbing

Dragging the scrubber holds the frame under the thumb and plays on when let go, firing neither `onPause` nor `onPlay`. Let go within 0.1 s of the end, it ends at once with `onPause` then `onEnded`, even on a stream still fetching; Play starts over. A video paused before the drag stays paused; `Space` during a drag hands play and pause back to the viewer.

## Props

| Prop                              | Type                                                                                      | Default                        |
| --------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------ |
| `src`                             | `string \| { src, type? }[]`: one URL, or encodings in order                              | —                              |
| `versions`                        | `{ src, audio?, quality?, qualityDetail? }[]`: dubs and resolutions, in place of `src`    | —                              |
| `defaultAudio` / `defaultQuality` | `string`: the version to start with; changed later, the player switches to it in place    | the first version's            |
| `layout`                          | `"default" \| "movie"`                                                                    | `"default"`                    |
| `poster`                          | `string`: the image before the first play                                                 | —                              |
| `title`                           | `string`: the accessible name, and the movie layout's heading                             | `"Video player"`               |
| `tracks`                          | `{ src, label, srcLang, kind?, default?, render? }[]`: WebVTT files, or drawn by `render` | `[]`                           |
| `subtitle`                        | `number`: the track shown, by its place in `tracks` (-1: off), set by the app             | the first `default` track      |
| `onSubtitleChange`                | `(index) => void`: the viewer chose a subtitle track (-1: off)                            | —                              |
| `onAudioChange`                   | `(audio) => void`: the viewer chose another audio                                         | —                              |
| `onQualityChange`                 | `(quality) => void`: the viewer chose another quality                                     | —                              |
| `loading`                         | `boolean`: a spinner over the picture while the app prepares what plays next              | `false`                        |
| `overlay`                         | `ReactNode`: the app's own prompt over everything, also in full screen                    | —                              |
| `previews`                        | `(seconds) => { src, width, height, x?, y? } \| undefined`: timeline stills               | —                              |
| `segments`                        | `{ start, end, label, onSkip?, auto? }[]`: stretches to offer a skip over, in seconds     | `[]`                           |
| `subtitleScale`                   | `number`: the subtitles' size against the default, which grows with the player's width    | `1`                            |
| `onBack`                          | `() => void`: movie layout, a back arrow before the title                                 | —                              |
| `onNext`                          | `() => void`: movie layout, a control that plays what comes next                          | —                              |
| `seasons`                         | `{ id, label, episodes?, count? }[]`: a series' episodes, behind an Episodes button       | `[]`                           |
| `currentEpisode`                  | `string`: the `id` of the episode playing                                                 | —                              |
| `onEpisodeSelect`                 | `(id) => void`: plays the episode chosen in the list                                      | —                              |
| `onSeasonOpen`                    | `(id) => void`: a season without `episodes` was opened; load them                         | —                              |
| `labels`                          | `Partial<VideoPlayerMessages>`: the player's words, over a LocaleProvider's               | English                        |
| `variant`                         | `"region" \| "card" \| "plain"`                                                           | `"region"`                     |
| `aspectRatio`                     | `number`: width over height of the frame                                                  | `16 / 9`                       |
| `startTime`                       | `number`: seconds; the video loads from there (to resume), not from the start             | —                              |
| `autoPlay`                        | `boolean`: only with `muted`                                                              | `false`                        |
| `loop`                            | `boolean`                                                                                 | `false`                        |
| `muted`                           | `boolean`: start muted                                                                    | `false`                        |
| `volumeStorageKey`                | `string`: keeps the viewer's volume and mute in localStorage under this key               | —                              |
| `pauseOthers`                     | `boolean`: starting it with sound pauses the other players with sound                     | `true`                         |
| `speeds`                          | `number[] \| false`: the speed menu                                                       | `[0.5, 0.75, 1, 1.25, 1.5, 2]` |
| `pictureInPicture`                | `boolean`: where the browser supports it                                                  | `true`                         |
| `fullscreen`                      | `boolean`: where the browser supports it                                                  | `true`                         |
| `pageShortcuts`                   | `boolean`: shortcuts work while nothing has focus, for a player that is the page          | `false`                        |
| `onPlay` / `onPause` / `onEnded`  | `() => void`                                                                              | —                              |
| `onTimeChange`                    | `(seconds: number) => void`: as the playhead moves                                        | —                              |
| `videoRef`                        | `Ref<HTMLVideoElement>`: the element, for anything else; a callback's cleanup runs        | —                              |

Other props go to the root `div`; its `ref` and `onFocus` join the player's own. Data attributes: `data-layout`, `data-variant`, `data-playing`, `data-fullscreen`, and `data-idle` while the controls have stepped back.

## Brand rules

- **Do** give every video a poster. A black frame before the first play looks broken.
- **Do** ship subtitles for anything with speech, on by default where people likely watch without sound.
- **Do** label a skip by what it passes over ("Skip intro", "Skip recap"), and only where the stretch is known, never guessed.
- **Do** name audio by language as people say it ("Deutsch") and quality by lines ("1080p").
- **Don't** autoplay with sound; autoplay only `muted`, where the video is the point of the page.
- **Don't** colour the scrubber or the play button. Progress is the foreground ink on the recessed track, like every slider.
- **Don't** round the default frame or give it a shadow; only `card` is an object.
- **Don't** put the player in a card inside a card. In a dialog, use `variant="plain"`.

## Another language

Words come from a LocaleProvider's `videoPlayer` messages (German in `@zonsh/ui/messages/de`); `labels` overrides any for one player. Lengths of time are functions, so each language phrases them its own way.

```tsx
<VideoPlayer
  labels={{
    play: "Wiedergabe",
    pause: "Pause",
    skipBack: (s) => `${s} Sekunden zurück`,
    duration: (s) => `${Math.floor(s / 60)} Minuten ${Math.floor(s % 60)} Sekunden`,
    position: (time, total) => `${time} von ${total}`,
    // …
  }}
/>
```

## Accessibility

- The player is a labelled group (`title` names it) and takes focus, so shortcuts work after a click on the picture; tabbed to, it shows the focus ring.
- Every control is a real button named for what it does now ("Pause", "Unmute", "Hide subtitles", "Leave picture in picture"); a changing name doesn't also report a pressed state. AirPlay, named the same either way, reports `aria-pressed`. Menus name their current choice ("Subtitles, Deutsch", "Quality, 1080p").
- The scrubber is a native range input that reads its value in words: "1 minute 15 seconds of 3 minutes".
- Keyboard focus on a control keeps the controls (and the movie fade and title) up while playing.
- An expired skip is gone for the keyboard and screen readers too.
- The timeline runs left to right on a right-to-left page, as media timelines do; each subtitle line takes its own direction, so Arabic or Hebrew reads from the right.
- In a contrast theme (Windows), the played timeline and the volume take the system highlight, and the thumbs an edge.
- WebVTT subtitles are drawn as text, in the page's fonts.

---

- Import: `import { VideoPlayer } from "@zonsh/ui"`
- Source: `packages/ui/src/components/video-player.tsx`
