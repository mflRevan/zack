# Avatar

```tsx
import { Avatar } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex items-center gap-4">
      <Avatar size="sm" name="Anna Becker" />
      <Avatar name="Jonas Weber" />
      <Avatar size="lg" name="Lea Schmitz" />
    </div>
  );
}
```

A person as a round image with a `--field-edge` ring, and mono initials from `name` while it loads or if it fails. 24, 32 and 40px; 80px (`xl`) for a profile page, 128px (`2xl`) for a picker.

## Usage

```tsx
import { Avatar, AvatarGroup } from "@zonsh/ui";

<Avatar name="Malik Mardan" src="/team/malik.jpg" />

<AvatarGroup max={3}>
  <Avatar name="…" />
</AvatarGroup>;
```

The props you'll reach for: `name`, `src`, `size`.

## When to use

- The signed-in user, workspace members, a note's author — real people only, never stock faces.

## Examples

### Group

Past `max`, the rest collapse into `+N`.

```tsx
import { Avatar, AvatarGroup } from "@zonsh/ui";

export function Group() {
  return (
    <div className="flex flex-col items-start gap-4">
      <AvatarGroup max={3}>
        <Avatar name="Anna Becker" />
        <Avatar name="Jonas Weber" />
        <Avatar name="Lea Schmitz" />
        <Avatar name="Tom Fischer" />
        <Avatar name="Mia Wagner" />
      </AvatarGroup>
      {/* Small: give the group the size too, so they overlap less and both initials show. */}
      <AvatarGroup max={3} size="sm">
        <Avatar size="sm" name="Anna Becker" />
        <Avatar size="sm" name="Jonas Weber" />
        <Avatar size="sm" name="Lea Schmitz" />
        <Avatar size="sm" name="Tom Fischer" />
      </AvatarGroup>
    </div>
  );
}
```

## Props

| Prop                | Type                                         | Default     |
| ------------------- | -------------------------------------------- | ----------- |
| `Avatar.src`        | `string`                                     | —           |
| `Avatar.name`       | `string` — `alt` and initials                | —           |
| `Avatar.fallback`   | `ReactNode` — overrides initials             | derived     |
| `Avatar.size`       | `"sm" \| "default" \| "lg" \| "xl" \| "2xl"` | `"default"` |
| `Avatar.imageProps` | Base UI `Avatar.Image` props                 | —           |
| `AvatarGroup.max`   | `number` — then `+N`                         | —           |
| `AvatarGroup.size`  | the avatars' size: the overlap and the `+N`  | `"default"` |

Other Base UI `Avatar.Root` props are forwarded.

## Brand rules

- **Do** match sizes within a group.
- **Do** use a status colour for a presence dot only with a text equivalent (a `Badge` with a label); never colour alone.
- **Don't** colour avatars for decoration: no per-person background colours. A person is not a category.
- **Don't** show placeholder people in marketing material.

## Accessibility

- The image's `alt` is `name`. The initials fallback is hidden from screen readers in favour of the full name.
- Omit `name` beside a visible name.

---

- Import: `import { Avatar, AvatarGroup } from "@zonsh/ui"`
- Source: `packages/ui/src/components/avatar.tsx`
- Primitive: `@base-ui/react/avatar` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/avatar.md`)
