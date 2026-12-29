# Changelog

## [Unreleased]

## [0.6.0] - 2026-12-29

- Document and test the offline date example with the broker's capability layout (#16)

## [0.5.0] - 2026-12-28

- Remove panic assumptions from date parsing and host test setup (#15)

## [0.4.0] - 2026-12-26

- Align cut-release workflow with current tooling
- ci: run for the merge queue (#11)
- ci: report component size; update wasmtime to 48.0.12 (#12)
- Preserve date validation errors and print standalone help once (#14)
- Release from main, without a pull request (#13)

## [0.3.1] - 2026-12-06

### Changed
- Update locked test dependencies to patched Wasmtime and refresh dependency policy.

## [0.3.0] - 2026-10-03

### Changed
- Adopt the published Dekopon 0.31.0 SDK and testkit for the stdio provider world.
- Rename the capability to `date.now` and retain broker-authorized clock reads and bounded date output.

## [0.2.0] - 2026-09-20

### Changed
- Move to provider SDK 0.18.0; caller behavior is unchanged.

### Added
- Initial bounded date command backed only by the authorized broker clock, with IANA timezones,
  supported strftime conversions, checked local calendar-day offsets, and pure command proposals.
- Shared CI/release callers and deterministic component/native broker authorization conformance.
