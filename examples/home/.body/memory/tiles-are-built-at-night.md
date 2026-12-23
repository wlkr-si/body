---
name: "Tiles are built at night"
description: "The full tile build takes 50 minutes and belongs on attic, not the laptop"
type: decision
---

Run the full tile build on `attic` after 22:00. It takes about 50 minutes and uses every core.

**Why:** two builds at once made the laptop unusable during a client call.

**How to use it:** for a quick look, build one region with `just tiles --region harbour`.
