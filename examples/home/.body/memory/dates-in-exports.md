---
name: "Dates in exports"
description: "Exports use ISO dates because a client importer rejected the local format"
type: fact
---

Every export writes dates as `2026-03-14`. A client’s importer read `03/04` as the fourth of March.
