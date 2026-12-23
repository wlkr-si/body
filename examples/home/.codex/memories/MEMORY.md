# Task Group: Lighthouse elevation import
scope: Importing survey elevation data without losing the coast.
applies_to: cwd=/dev/lighthouse; reuse_rule=check the data version first

- The survey uses -9999 for sea. Turn it into nothing before smoothing, or the coast sinks.
- rollout: updated_at=2026-12-02T10:00:00+00:00, thread_id=example

# Task Group: Atlas site print styles
scope: Printing a map on A4 without a blank second page.
applies_to: cwd=/dev/atlas-site; reuse_rule=stable

- Give the map a fixed height in millimetres for print.
- rollout: updated_at=2026-11-20T10:00:00+00:00, thread_id=example
