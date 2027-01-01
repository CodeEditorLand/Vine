# [`Vine`][Vine] 🌿 - gRPC Protocol Element

[`Vine`][Vine] 🌿 is the gRPC protocol definition and transport layer of
CodeEditorLand. It defines the strongly-typed IPC contracts between
[`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋, ships the shared Rust
transport, route, and security scaffolding, and serves [`Air`][Air] 🪁 and
[`Wind`][Wind] 🍃 as additional gRPC consumers.

Refer to [Architecture.md][Architecture] for protocol-layer diagrams, service
definitions, route and security tables, and build details, and to
[DeepDive.md][DeepDive] for the module-by-module walkthrough, data flow, and
protocol inventory.

---

## Table of Contents 📑

1. [Current Shape](#current-shape)
2. [Source Map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current Shape 🧭

- **Protocol owner.** `Proto/Vine.proto` is `proto3` in package
  [`Vine`][Vine] 🌿 with three services (`MountainService`, `CocoonService`,
  `RendererService`), 13 RPCs, 182 messages, and 3 enums.
- **Rust bindings.** `Configuration/Build.rs` compiles `Proto/Vine.proto` with
  `tonic_prost_build` into the build output directory (included by
  `Configuration/Source/Generated.rs`) and emits the protocol descriptor
  (decoded by `Configuration/Source/Protocol/`).
- **Maintain-generated handlers.** `Configuration/Generated/Protocol.proto`
  carries 172 shape-level `ExtHostRPC` RPCs; `Configuration/Generated/RPC.rs`
  and `Configuration/Generated/Module.rs` complete the generated tree. Maintain
  Codegen Protocol writes all three. `Protocol_Generated` is off by default and
  compiles the generated bindings and handler rows when enabled.
- **TypeScript.** There is no generated TypeScript proto tree.
  [`Cocoon`][Cocoon] 🦋 and [`Wind`][Wind] 🍃 use the shared [`Wind`][Wind] 🍃
  generic proto3 codec and gRPC framing over `node:http2` / `fetch`.
- **Transport.** TCP loopback `[::1]` by default: [`Mountain`][Mountain] ⛰️ on
  `50051`, [`Cocoon`][Cocoon] 🦋 on `50052`, [`Air`][Air] 🪁 on `50053`. Route
  policy (`LandRoute` / `LandProfile`) selects `Disabled`, `Loopback`, `Bridge`,
  or `Remote`; `Remote` allows non-loopback only with `TLS=Required`.
- **Security.** Per-session token `VINE_AUTH_TOKEN` sent as the
  `x-vine-auth-token` metadata key, compared in constant time; optional TLS via
  `MOUNTAIN_ENABLE_TLS`, `MOUNTAIN_TLS_CERT`, `MOUNTAIN_TLS_KEY`, and
  `MOUNTAIN_TLS_CA`.
- **Multiplexer.** `Configuration/Source/Multiplexer/` keeps one bidirectional
  HTTP/2 stream per sidecar, activated when `LAND_VINE_STREAMING=1` and the
  `multiplexer` feature are on. Failures are typed `Delivery` outcomes; it does
  not retry.
- **Binary.** `DescriptorMain` (`Configuration/Source/Bin/DescriptorMain.rs`)
  exposes `Export --Out <path>` to write the protocol descriptor as JSON.
- **Consumers.** [`Mountain`][Mountain] ⛰️ hosts the gRPC server;
  [`Cocoon`][Cocoon] 🦋 is the client and `CocoonService` server;
  [`Air`][Air] 🪁 hosts `AirService` on `50053`; [`Wind`][Wind] 🍃's
  `gRPCChannelClient` calls `RendererService` on the `VinegRPC` / `VinegRPCWeb`
  routes.
- **Telemetry.** Land telemetry is OTLP-only and dev opt-in; [`Vine`][Vine] 🌿
  carries no telemetry emitter, only tag-gated debug logging (`LAND_DEV_LOG`).
- **Build scripts.** [`Maintain`][Maintain] 💪🏻 owns the build/update/format CLI;
  [`Vine`][Vine] 🌿 keeps its own test gate script `Test/Run.sh`. Land builds a
  single Variant through `Maintain Build --Variant <name>` (with
  `--Profile <name>` selecting the profile).

---

## Source Map 🗺️

| Path                                         | Purpose                                                                                                                                                               |
| -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Proto/Vine.proto`                           | Hand-authored gRPC schema                                                                                                                                             |
| `Configuration/Generated/`                   | Maintain Codegen Protocol output: `Configuration/Generated/Protocol.proto`, `Configuration/Generated/RPC.rs`, `Configuration/Generated/Module.rs`                     |
| `Configuration/Build.rs`                     | Build script for `Proto/Vine.proto` and the Maintain Codegen Protocol `Configuration/Generated/Protocol.proto`                                                        |
| `Configuration/Source/Library.rs`            | Crate root: module tree and default constants                                                                                                                         |
| `Configuration/Source/CLI.rs`                | `DescriptorMain` parser and dispatch                                                                                                                                  |
| `Configuration/Source/Bin/DescriptorMain.rs` | `DescriptorMain` binary entry                                                                                                                                         |
| `Configuration/Source/Host.rs`               | Embedder seam (`VineHost`, `ApplicationStateAccess`, `RendererEmitter`); IPC provider trait is owned by Common (`Common::Workbench::IPC::Provider::IPCProviderTrait`) |
| `Configuration/Source/Generated.rs`          | Includes the generated `OUT_DIR` bindings                                                                                                                             |
| `Configuration/Source/ProtocolService.rs`    | Generated `ExtHostRpc` dispatch into `Configuration/Generated/RPC.rs` rows                                                                                            |
| `Configuration/Source/Protocol/`             | Decodes the embedded descriptor and queries files, messages, methods                                                                                                  |
| `Configuration/Source/Transfer/`             | Bytes, envelope, stat, and uint64 transfers                                                                                                                           |
| `Configuration/Source/Route/`                | Route environment, tables, guards, and policy resolution                                                                                                              |
| `Configuration/Source/Security/`             | Session token, loopback assertion, and TLS helpers                                                                                                                    |
| `Configuration/Source/Policy/`               | Ports, addresses, timeouts, and capacity ceilings                                                                                                                     |
| `Configuration/Source/Server/`               | Bind helpers, connection limit, notification handlers, session interceptor                                                                                            |
| `Configuration/Source/Client/`               | Connection pool, dispatch, lifecycle, and contract types                                                                                                              |
| `Configuration/Source/Multiplexer/`          | Bidirectional streaming multiplexer                                                                                                                                   |
| `Configuration/Source/Boundary/`             | Product-plane boundary gate                                                                                                                                           |
| `Configuration/Source/Error.rs`              | `VineError` and `Delivery`                                                                                                                                            |
| `Configuration/Source/DevLog.rs`             | Tag-gated, debug-only logging                                                                                                                                         |
| `Configuration/Source/Assembly.rs`           | Composite assembly for the Element                                                                                                                                    |
| `Test/`                                      | Gate, integration, route, security, and ProtocolService tests                                                                                                         |
| `Test/Run.sh`                                | [`Vine`][Vine] 🌿 gate chain                                                                                                                                          |

---

## Boundaries 🚧

- **Not the concrete services.** [`Mountain`][Mountain] ⛰️,
  [`Cocoon`][Cocoon] 🦋, and [`Air`][Air] 🪁 own the service implementations;
  [`Vine`][Vine] 🌿 owns the schema and the shared Rust scaffolding.
- **Not the default renderer transport.** Tauri invoke is the default;
  [`Wind`][Wind] 🍃 selects `Vine.RendererService` only for `VinegRPC` /
  `VinegRPCWeb`.
- **Not a TypeScript proto generator.** The shared [`Wind`][Wind] 🍃 generic
  codec is the one TypeScript wire implementation.
- **Not the build driver.** [`Maintain`][Maintain] 💪🏻 owns build orchestration,
  profiles, and variants; [`Vine`][Vine] 🌿 keeps its own test gate script.
- **Generated tree is Maintain Codegen Protocol output.**
  `Configuration/Generated/` is generated; hand edits are refused by the
  boundary gate.
- **Scope.** [`Vine`][Vine] 🌿 does not edit `Documentation/Rust/**`,
  `Configuration/Generated/**`, `Source/Generated/**`, or `Target/**` as source;
  those are generated or build-artifact surfaces.

---

## Related Documentation 📖

- [Architecture.md][Architecture] - protocol layer, services, routes, and build
  details
- [DeepDive.md][DeepDive] - module map, data flow, and protocol inventory
- [InterComponentProtocol][InterComponentProtocol] - full protocol specification
- [Building][Building] - build commands and the single-Variant build model

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Vine) |
[Report an Issue](https://github.com/CodeEditorLand/Vine/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Architecture]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[Building]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[DeepDive]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/DeepDive.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
