# SOP: updating the README hero image

Use `scripts/make-preview.py` to make a dark-theme PDH Cut preview from a fresh window capture.

## Steps

1. **Run the app** — `cd src && cargo run --release -p pdh-cut`. Stage something
   presentable: clips in the media bin, a few tracks on the timeline, the
   playhead somewhere interesting. Avoid personal file names in the media
   panel. Make the window wide (the composite assumes a landscape window).

2. **Capture the window.** In dark theme, press `⌘⇧4`, then `Space`, then
   click the PDH Cut window. macOS saves the window with a transparent margin
   and its drop shadow; the script trims that away itself.

3. **Build the composite:**

   ```sh
   cp ~/Desktop/Screenshot*<time>*.png assets/editor-dark.png
   scripts/make-preview.py
   ```

   Tab-complete or glob the screenshot path: macOS puts a narrow no-break
   space before "AM"/"PM" in the file name. The script needs Pillow
   (`pip install pillow`). Pass explicit paths to build from somewhere else:
   `scripts/make-preview.py in.png out.png`.

4. **Check the result** — open `assets/editor.png`. The window should sit
   centred with the timeline running off the bottom edge. Backdrop colours,
   corner radii, and the crop height are constants at the top of the script.
