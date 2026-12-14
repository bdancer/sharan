# Sizes and distances

One unit is 2.5 pixels: the screen is 412.8 x 908.8 units. The numbers live in one place, `home/Look.qml` (`Skin.qml` adds what only
Silica's parts need). They come from the phone's own `Theme`, so our screens and Jolla's pages use the same ones.
Colors, sizes, text sizes, round corners and durations all have names there; only fingers (how far is a swipe) keep numbers.
`node test_design.js` finds loose ones and checks the contrast; `uv run bench.py measure [program]` measures the open screen (`Ruler.qml`).

**Distances** `s4 s8 s12 s16 s24 s32 s48`. Nothing in between.
**Gutter** 18 (`gutter`, the phone's page margin, 46 px): screen's edge to card and page title, card's edge to its text.

| Where | Rule |
|---|---|
| Page | title and cards start at 18; row texts, headings and explanations at 36 (`text`); in a list without cards all of them at 18 |
| Under the notch | letters begin at least 16 below it (`underNotch`); beside it everything ends 4 before its round shoulder (`shoulder`, 14) |
| Page title | its letters 12 or more under the back button, at the same height on every page; 8 to what follows it; under a title a heading has 8 above |
| Section heading | 24 above, 8 below |
| Row | at least 48 high, 12 above and below its text, separator starts at the text |
| Title with a smaller text under it | 4 between them, in every row and notification |
| Icon in a row | 24 in the secondary color (colored tile 32), then 12 to the text; a row that opens a page has only its arrow |
| Value at the right | 12 to its arrow; nothing to show, or its service doesn't answer: "Not Available", a switch is dimmed |
| Text field | a row like the others; 4 between cursor and placeholder |
| Dialog | card 8 from the screen's edges, 24 inside; 8 title to text, 16 text to controls, 16 controls to buttons, 24 below |
| Buttons | 48 high, round ends, 12 between two |
| Switches and fields in a dialog | no card of their own, edges like the buttons |
| Number pad | keys 80 wide and high, 24 and 16 between them (8 between the rows of the dialer in landscape); digit and letters are centered together, at least 6 inside the circle |
| Bar of shares (Storage) | 24 high, its names 12 below it |

**Round corners** 24 dialogs, sheets, folders; 16 cards; 12 fields, small parts. Buttons are half their height.
Something square in a rounded tile is as far from the curve as from the sides, within 1.5: folder 9 inside and 4 between its icons.
**Words** US English, Title Case for titles, rows and buttons, sentences stay sentences (`texts.py`).
**Text** `tiny` 13, `small` 15, `body` 18, `title` 22, `heading` 28 (the clocks have their own, and Figtree's digits: `fonts/Clock.ttf`). Line pitch 1.38 of the size.
**A ringing call** is answered by a tap (Decline left, Accept right, 80 wide, 48 above the bottom) only when the phone was in use as it came: lit and unlocked for 3 seconds. Every other one by a swipe. Chosen once for a call; the first 0.7 seconds take no tap.
**Weather** on the home screen never lies on an icon: with icons in the top row only picture and temperature, then nothing. Any touch closes its panel, except on the places, the settings button and sliding over
the 24 hours. The lock screen can show every place and change nothing. Only coordinates (two decimals) and a typed name go out, and only while somebody looks; nothing before a city is chosen.
**Touch** at least 48 x 48, faces at least 8 apart. A small sign (back button 32, remove badge 22) has a 48 area around it.
**Contrast** text at least 4.5:1 on everything it lies on, in all 12 themes.

## The round corners of the glass

`corner` (top, 35 px) and `cornerBelow` (40 px) are what the phone says about itself. Everything near a corner keeps 8 from the top, the
side and the curve. For something round of radius b, `tuck(b, corner)` gives the distance of its centre from both edges. The back and menu
buttons use it. With the real radii the two edges decide; with a rounder glass (checked with 80 px) the buttons move in by themselves.

## Measured on the phone

Each line names one thing: EDGE (on no allowed line and not centred), GAP and HEADING (a distance that is not in the list), GLUED (title and
text closer than 3.5), SMALL and CLOSE (touch), CUT, TRIMMED, OUT, OVER and
TINY (text), LEAVES (out of its card), TITLE (distance under the page title), NOTCH (closer than 4 to it), UNDER (letters right under it), PATH and LAST WORD (bad line breaks), ICON (over 28 in a row), CORNER (the glass), CURVE and ROUND
(text and pictures in round shapes).

Accepted, with the reason:
- Dock: radius is that of its icons + 16, so the two curves run side by side.
- Remove badge (22) overlaps its icon, its 48 area reaches over it: that is what a badge is.
- Status bar: beside the notch there are 26 units, so clock and signs sit closer than 8 to the top edge (about 7).
- Links inside a text are as high as their line. The dialer's Call button keeps 17 from the keys.
- Rows in a list touch each other: CLOSE is not asked of rows as wide as the screen.
- Status, volume and folder pictures, the notch, the keyboard and the drawings in icons have sizes of their own (`u`).
- Icon tile radius 17 (icons), 9 (row tiles): the same share of their size.
- Pages of Jolla's with one centred text (Backup, VPN without a connection) keep its place.
