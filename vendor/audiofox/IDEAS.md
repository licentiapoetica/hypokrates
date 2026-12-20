# Ideas

This a living document of ideas and propositions to guide the future of Audiofox. This document makes no guarantees, but does indicate interest and exploration.

## Standard API - `audiofox::start()`

Windows:

1. [ ] Streams on Windows do not reconnect to their targets like they do on macOS and Linux. Bringing this feature to Windows would make it a unified standard.
2. [x] `sysinfo` is a somewhat heavy crate for simply listing processes, and does not have a callback mechanism for process listing (_Related to 1_). A lighter alternative could potentially decrease build times, which are relatively high on Windows.

Linux:

1. [ ] Certain apps set their `node.name` field blank, or have additional qualifying information useful for constructing a `SourceName` (e.g., `application.name`, `media.name`). Providing this information would enhance display and avoid collisions.

## Advanced API - `audiofox::start_advanced()`

The design goal of Audiofox v1.0.0 was to make audio capture simple and predictable, ultimately seeking to minimize platform-specific knowledge and code for the end-user as much as possible. It thus does not take advantage of platform-specific features that advanced or specialized uses would benefit from.

`start_advanced` would keep the existing API intact, while permitting a range of advanced behavior through the specification of flags. These flags would allow for the activation (or removal) of features that are only available on certain platforms, or could result in behavior only desirable in certain scenarios. This would lower the barrier to contribution, accommodate for specialized use-cases, and would otherwise be interoperable with the standard API.

`start_advanced` would function as a toolkit that leaves the implementation up to the caller; the library has no way of knowing which apps support per-node linking, for example. Audiofox will still make an effort to document eccentricities, but these features will only ensure they function as described, _not_ that they will work for all possible scenarios like `audiofox::start()`.

None of the above implies the deprioritization of the standard API; this would merely be a set of extensions for those who need to break the guarantees the library provides.
