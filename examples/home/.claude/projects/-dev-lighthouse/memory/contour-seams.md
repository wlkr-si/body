---
name: contour-seams
description: "Contours show a seam at tile edges unless tiles overlap by 8 pixels"
metadata:
  type: project
---

Contours break at tile edges when each tile is simplified alone.

- Render every tile with an 8 pixel overlap, then clip.
- Check the harbour at zoom 14, where the seam was easiest to see.
