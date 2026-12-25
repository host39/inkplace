# Inkspace Brand Kit

The brand for **Inkspace**, one place to find and edit documents, spreadsheets and presentations from all your homelab storage.

The logo is **Fanned Sheets**: three sheets spread like cards in a hand, a white document in front with a coral sheet and a light blue sheet behind it, on a cobalt rounded square.

## What's Inside

- `logo/svg` and `logo/png`: every form of the logo.
  - `inkspace-icon`: the mark on its cobalt tile, the default. `-on-dark` is for very dark backgrounds, `-light` is the light tile for light surfaces.
  - `inkspace-lockup`: icon plus wordmark. Use this wherever there is room. `-white` is for dark backgrounds.
  - `inkspace-wordmark`: "Inkspace" alone, in Inter Display Bold converted to outlines (no font needed). `-white` is for dark backgrounds.
  - `inkspace-monochrome`: one colour on transparent, for themed icons, pinned tabs and print. `-white` is for dark backgrounds.
- `icons`: PNGs from 16 to 1024 px (`icon-*`) and on the light tile (`icon-light-*`), `favicon.ico` (16, 32, 48), `favicon.svg` and `favicon-dark.svg`, `apple-touch-icon-180.png`, `android-chrome-192.png` and `-512.png`, `maskable-192.png` and `-512.png`, `monochrome-432.png`, and a `site.webmanifest`.
- `social`: `github-avatar-500` and `banner-1280x640` (repo social preview, README header), plus a dark banner.
- `colors`: `palette.css` (CSS variables as light-dark() pairs), `tokens.json`, `palette.svg` and `palette.png`.

## Quick Use

Repo social preview: Settings, General, Social preview, upload `social/banner-1280x640.png`.

README header (paths assume the kit sits in `docs/brand/`):

```html
<p align="center">
  <img alt="" src="docs/brand/logo/svg/inkspace-icon.svg" width="88" height="88">
</p>
```

Website `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
<link rel="manifest" href="/site.webmanifest">
```

## Colours

Contrast is WCAG 2.x, against the canvas for text tokens and against accent-strong for on-accent.

| Token | Light | Dark | Use | Contrast |
| --- | --- | --- | --- | --- |
| canvas | #F5F7FC | #0F1320 | Page background | - |
| surface | #FFFFFF | #171C2B | File cards, panels | - |
| line | #DCE2F0 | #2A3247 | Dividers | - |
| fg | #16224A | #EDF0F8 | Body text, titles | 14.4 / 16.2 |
| muted | #56607A | #A7B0C6 | Secondary text | 5.8 / 8.5 |
| accent | #FF8A65 | #FF9B7A | Highlights, active file (shapes only) | - |
| accent-strong | #2443A6 | #7C97F0 | Primary button fill | - |
| on-accent | #FFFFFF | #0F1320 | Text on accent-strong | 8.6 / 6.6 |
| accent-text | #2443A6 | #9DB2F5 | Links, active tab | 8.1 / 8.9 |
| doc | #1A56DB | #5B8DEF | Document file type (shapes only) | - |
| sheet | #137333 | #4CB874 | Spreadsheet file type (shapes only) | - |
| slide | #C2410C | #F07A45 | Presentation file type (shapes only) | - |

## Fonts

IBM Plex Sans for the interface and Source Serif 4 inside documents. The wordmark is Inter Display Bold, already outlined. All are under the SIL Open Font License; ship them as local `woff2` files in the app rather than loading them from a font service.

## Rules

- Clear space around the icon is at least a quarter of its width.
- Smallest sizes: icon 16 px (use the favicon files at 32 px and below), lockup 120 px wide.
- Keep the white document in front, the coral sheet on the left and the light blue sheet on the right.
- In text, write "Inkspace" with a capital I.
- Use the files as they are: no stretching, rotating, outlines, shadows or gradients.
- On dark backgrounds use the on-dark icon and the `-white` lockup and wordmark.

## Trademark

The Inkspace™ name and logo are trademarks of this project. The repository's license does not cover them or the image files in this folder, and nobody may use them for another project. See [TRADEMARKS.md](../../TRADEMARKS.md).
