# Tidewatch 2.4

Tidewatch reads **tide gauge** data and draws charts in the terminal. This
release adds the `--station` filter and fixes the ~~UTC-only~~ time zone bug.
Read the [upgrade guide](https://example.com/upgrade) before you install.

## What changed

| Area   | Change                                  | Status |
|:-------|:----------------------------------------|:------:|
| Import | Reads CSV and NetCDF files              |  Done  |
| Charts | Draws a forecast for the next 7 days    |  Done  |
| Alerts | Sends a message at the high-water mark  |  Beta  |

## Try it

```python
def high_water(levels, mark=1.8):
    """Return the readings above the mark."""
    return [x for x in levels if x.height > mark]
```

## Before you upgrade

- [x] Back up `~/.config/tidewatch`
- [ ] Run `tidewatch migrate`

> [!WARNING]
> Version 2.4 changes the cache format. Older versions cannot read it.
