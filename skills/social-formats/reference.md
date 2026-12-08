# Formats (as of 2026-10)

Pixel sizes are what to export; safe areas are where text, logo, faces and the CTA go (the rest
may be covered by the app's UI). Verticals: 1080 × 1920 unless said otherwise.

## Vertical video and stories (9:16)

| Placement | Size | Keep clear | Length |
|---|---|---|---|
| Instagram Reels | 1080 × 1920 | top 220 px, bottom 420 px, right 120 px, left 60 px | up to 3 min (15–30 s works best for ads) |
| Instagram / Facebook Stories | 1080 × 1920 | top 250 px, bottom 340 px | 15 s per card for ads |
| TikTok | 1080 × 1920 | top 150 px, bottom 480 px, right 140 px, left 60 px | 9–60 s typical |
| YouTube Shorts | 1080 × 1920 | top 200 px, bottom 400 px, right 120 px | up to 3 min |
| Facebook Reels | 1080 × 1920 | top 250 px, bottom 420 px, right 120 px | up to 90 s |

The safe band common to all of them: **x 180–900, y 250–1420** (720 × 1170 in the middle). Put the
text, the faces and the CTA there when one file goes to several platforms; the bottom 500 px hold
the platforms' captions and buttons. These margins move with app updates: look at a current
screenshot of the platform when it matters.

## Feed posts

| Placement | Size | Note |
|---|---|---|
| Instagram feed, portrait | 1080 × 1350 (4:5) | the profile grid shows the middle 3:4 (1080 × 1440 is also accepted) |
| Instagram feed, square | 1080 × 1080 | |
| Facebook feed | 1080 × 1350 or 1080 × 1080 | link image 1200 × 630 |
| LinkedIn feed | 1200 × 627 (1.91:1), 1080 × 1080, 1080 × 1350 | |
| X post | 1600 × 900 (16:9) or 1080 × 1350 | |
| Pinterest pin | 1000 × 1500 (2:3) | |

## Horizontal video and thumbnails

| Placement | Size | Note |
|---|---|---|
| YouTube video | 1920 × 1080 (or 3840 × 2160) | |
| YouTube thumbnail | 1280 × 720, JPG or PNG, under 2 MB | the bottom-right corner gets the duration badge |
| LinkedIn / X video | 1920 × 1080 or 1080 × 1080 | |

## Covers and headers

| Placement | Size | Safe area |
|---|---|---|
| Facebook page cover | 1640 × 624 | middle 1640 × 462 (mobile crops the sides: keep x 220–1420) |
| LinkedIn company cover | 1128 × 191 | the logo covers the bottom left |
| X header | 1500 × 500 | the profile photo covers the bottom left; keep y 60–440 |
| YouTube channel banner | 2560 × 1440 | everything important in the middle 1546 × 423 |

## Launch and listing pages (as of 2026-12)

| Placement | Size | Note |
|---|---|---|
| Product Hunt thumbnail | 240 × 240 (make 480 × 480 too) | the logo or icon alone; PNG, or a short GIF under 3 MB; read at the size of a list entry |
| Product Hunt gallery | 1270 × 760 | at least 2, usually 4–6; the first is what shows when the launch is shared; one line and one real screen each |
| Product Hunt demo | a link to a hosted video, 16:9, under 2 min | not uploaded as a file; the product on screen in the first seconds |
| Link preview of the product's page | 1200 × 630 | the skill `web-images` has the safe area |
| Repository social preview | 1280 × 640 (2:1) | keep text inside the middle; shown in link cards |
| LinkedIn personal cover | 1584 × 396 (4:1) | the profile photo covers the bottom left |

Listing limits change: confirm them on the submission form (Product Hunt: tagline 60 characters,
description 260).
## Broadcast, public screens and web heroes

| Use | Size, rate and length | File | Sound | Layout |
|---|---|---|---|---|
| TV broadcast (HD) | 1920 × 1080; 25 fps or 29.97 fps by region; the slot's length to the frame | ProRes 422 HQ (FilmCraft `file.exportMedia` with `format: "prores"`, `proresProfile: "hq"`) | −23 LUFS (EBU R128) or −24 LKFS (ATSC A/85), set with `loudnessLufs` | text and logos inside the middle 90 % of the frame (title-safe), everything that matters inside 93 % (action-safe) |
| Screen in a public place (out-of-home, signage) | the screen's own pixel size from its operator, never scaled; a loop of 8–15 s | MP4 (H.264) or ProRes, as the operator asks | usually none: it has to work silent | few words in very large type, high contrast, understood in two seconds from a distance; the last frame leads back into the first |
| Website hero or background video | 16:9 or the shape of its box, at most 1920 × 1080; a loop of 5–15 s | MP4 (H.264) at 2–6 Mbit/s (`bitrateKbps`), under about 5 MB, exported with `audio: false`; a poster image of the first frame (PNG or JPG) | none: browsers start only muted video by themselves | nothing that must be read in the video (the page's text lies over it); a seamless loop, calm enough to sit behind text |

- **Broadcast:** the broadcaster's own delivery sheet wins over this row (codec, loudness, a
  slate, a version without text): ask for it, and say in the summary when there was none.
- **A WebM copy** of a web hero only when your tool list has `media_tools` and it lists a
  converter; otherwise say that the MP4 is the only file.
- **One master for several shapes:** keep the title, the product and the logo inside the middle
  square of a 16:9 master. The 1:1 and 4:5 versions are then light crops, and only 9:16 needs a
  real re-layout (restack: the headline above the product, captions above the bottom band).
  A shorter cut (6 s or 15 s from a 30 s) is timed again around the hook and the payoff, never
  just trimmed.
- Checks before any video is handed over: skill `delivery-handoff` (reference › Video: check
  before hand-over).

## Export settings

- **Stills:** PNG for graphics and text, JPG (quality ~85) for photos, sRGB.
- **Video:** MP4, H.264, 1080p, 30 fps (25 for PAL footage, keep the source's rate), about 8–12 Mbit/s;
  audio AAC 48 kHz stereo, around −14 LUFS. Burned-in captions: most feeds play muted.
- **Organic posts with music:** a trending sound added in the app reaches more people than music
  baked into the file; bake the music in for ads and where the app cannot add a sound.
