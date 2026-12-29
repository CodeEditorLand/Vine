# [Vine][Vine] 🌿 - Deep Dive

[Vine][Vine] 🌿 provides the gRPC protocol layer within the Land ecosystem.
[**Vine**][Vine] 🌿 defines the strongly-typed inter-process communication
contracts used between [Mountain][Mountain] ⛰️ and [Cocoon][Cocoon] 🦋, with
[Air][Air] 🪁 and [Wind][Wind] 🍃 as additional gRPC consumers, and ships the
shared Rust transport, route, and security scaffolding those embedders use.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Data Flow](#data-flow)
4. [Protocol Inventory](#protocol-inventory)
5. [Integration Points](#integration-points)
6. [Configuration](#configuration)
7. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

[Vine][Vine] 🌿 is a contract-first protocol layer. `Proto/Vine.proto` is the
source of truth; generated Rust code via `prost`/`tonic` is shared by
[Mountain][Mountain] ⛰️, [Air][Air] 🪁, and [Cocoon][Cocoon] 🦋.
`Configuration/Build.rs` emits the generated bindings and the protocol
descriptor into `OUT_DIR`, and `Configuration/Source/` holds the runtime modules
that embedders consume.

```mermaid
graph TB
    subgraph "Vine - Protocol Layer"
        VineProto["Proto/Vine.proto<br/>Mountain / Cocoon / Renderer services"]
        WaterProto["Configuration/Generated/Water.proto<br/>ExtHostRPC entries"]
        Generated["Configuration/Source/Generated.rs<br/>prost + tonic output"]
        Protocol["Configuration/Source/Protocol/<br/>decoded descriptor"]
        Host["Configuration/Source/Host.rs<br/>VineHost embedder seam"]
    end

    subgraph "Mountain - gRPC Server Host"
        VineServer["Mountain Vine server<br/>tonic:50051"]
    end

    subgraph "Clients"
        CocoonClient["Cocoon relay<br/>Node.js http2 client"]
        CocoonServer["Cocoon Vine server<br/>Node.js http2:50052"]
        AirClient["Air<br/>AirService:50053"]
        WindClient["Wind gRPCChannelClient<br/>RendererService"]
    end

    VineProto --> Generated
    VineProto --> Protocol
    WaterProto --> Generated
    Generated --> VineServer
    Generated --> AirClient
    VineProto --> CocoonClient
    VineProto --> CocoonServer
    VineProto --> WindClient
    Host --> VineServer
```

---

## Key Modules 🗺️

| Path                                         | Description                                                                                                                                                                               |
| :------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Proto/Vine.proto`                           | Hand-authored gRPC schema (three services, 13 RPCs, 182 messages, 3 enums)                                                                                                                |
| `Configuration/Generated/`                   | [Water][Water] 💧 Emit contract: `Configuration/Generated/Water.proto`, `Configuration/Generated/RPC.rs`, `Configuration/Generated/Module.rs`                                          |
| `Configuration/Build.rs`                     | Build script: compiles `Proto/Vine.proto` and, under `Water_Generated`, `Configuration/Generated/Water.proto`                                                                             |
| `Configuration/Source/Library.rs`            | Crate root: module tree, `ProtocolVersion`, default address/size/timeout views of `Policy`                                                                                                |
| `Configuration/Source/Host.rs`               | `VineHost` + `ApplicationStateAccess` / `RendererEmitter` / `IPCProvider` embedder seam                                                                                                   |
| `Configuration/Source/Generated.rs`          | Includes the generated `OUT_DIR` bindings: prost-built types + tonic clients/servers                                                                                                      |
| `Configuration/Source/WaterService.rs`       | `WaterService::Route` / `Outcome` + generated `ExtHostRpc` trait dispatch into the `Configuration/Generated/RPC.rs` rows                                                                  |
| `Configuration/Source/Boundary.rs`           | Product-plane boundary gate (`Report`, `Check`): generated tree == manifest, proto↔rows parity                                                                                            |
| `Configuration/Source/Route.rs`              | Route-aware transport/security policy: `LandRoute*` record -> `Policy`; `ROUTES` maps R1-R43 and every profile name                                                                       |
| `Configuration/Source/Policy.rs`             | One home for ports, addresses, timeouts, and capacity ceilings                                                                                                                            |
| `Configuration/Source/Security.rs`           | Session token, loopback assertion, and optional TLS helpers                                                                                                                               |
| `Configuration/Source/Protocol.rs`           | Decodes the embedded `FileDescriptorSet` and queries files, messages, and methods                                                                                                         |
| `Configuration/Source/Transfer.rs`           | Declared representation transfers: `Bytes`, `Envelope`, `Stat`, `Uint64`, `TransferError`                                                                                                 |
| `Configuration/Source/Multiplexer.rs`        | Bidirectional streaming envelope multiplexer (`LAND_VINE_STREAMING=1`)                                                                                                                    |
| `Configuration/Source/Client.rs`             | Client categories: `Connection`, `Contract`, `Dispatch`, `Lifecycle`, `State`                                                                                                             |
| `Configuration/Source/Server.rs`             | Server scaffolding: `Constants`, `ConnectionLimit`, `ValidateSocketAddress`, `SpawnBindTask`, `Notification`, `Security`                                                                  |
| `Configuration/Source/Error.rs`              | Canonical `VineError` variants and `Delivery` outcomes                                                                                                                                    |
| `Configuration/Source/DevLog.rs`             | Tag-gated, debug-only logging (`LAND_DEV_LOG`)                                                                                                                                            |
| `Configuration/Source/Assembly.rs`           | Composite assembly for the Element                                                                                                                                                        |
| `Configuration/Source/CLI.rs`                | `DescriptorMain` parser and dispatch (`Export --Out`)                                                                                                                                     |
| `Configuration/Source/Bin/DescriptorMain.rs` | `DescriptorMain` binary entry                                                                                                                                                             |
| `Configuration/Source/Client/`               | Connection pool, dispatch, lifecycle, and contract types                                                                                                                                  |
| `Configuration/Source/Server/`               | Connection limit, bind helpers, notification handlers, session interceptor                                                                                                                |
| `Configuration/Source/Multiplexer/`          | `Core` and `State` categories for the streaming path                                                                                                                                      |
| `Configuration/Source/Route/`                | `Environment` and `Security` categories: env names, tables, guards, policy resolution                                                                                                     |
| `Configuration/Source/Security/`             | `Env`, `Loopback`, `TLS`, and `Token` modules                                                                                                                                             |
| `Configuration/Source/Protocol/`             | `Artifact`, `Contract`, `Decode`, and `Query` modules                                                                                                                                     |
| `Configuration/Source/Transfer/`             | Transfer validation for bytes, envelopes, stats, and uint64 values                                                                                                                        |
| `Configuration/Source/WaterService/`         | `Generated`, `Outcome`, and `Route` modules                                                                                                                                               |
| `Configuration/Source/Boundary/`             | `Check`, `Inspect`, `Report`, `Rule`, `Scan`, and `Summary`                                                                                                                               |
| `Configuration/Source/Policy/`               | `Capacity`, `Endpoint`, and `Transport` constants                                                                                                                                         |
| `Test/`                                      | Gate, integration, route, security, and WaterService test targets                                                                                                                         |
| `Test/Run.sh`                                | [Vine][Vine] 🌿 gate chain: gate targets, multiplexer tests, library tests, builds                                                                                                        |

The protocol implementation spans [Mountain][Mountain] ⛰️'s
[Vine/Server](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/Vine/Server)
(server), [Air][Air] 🪁's
[Vine](https://github.com/CodeEditorLand/Air/tree/Current/Configuration/Source/Vine) 🌿
(server and client), and [Cocoon][Cocoon] 🦋's
[Protocol/Relay.ts](https://github.com/CodeEditorLand/Cocoon/tree/Current/Source/Protocol/Relay.ts)
(client) and
[Protocol/Server.ts](https://github.com/CodeEditorLand/Cocoon/tree/Current/Source/Protocol/Server.ts)
(server). The [Vine][Vine] 🌿 Element owns the schema and shared Rust types; the
`ExtHostRPC/*` handler rows and `Configuration/Generated/Water.proto` are
generated by [Water][Water] 💧 Emit from the resolved `RouteState` ProductTile
rows and consumed by `WaterService`.

---

## Data Flow 🔄

The following diagram shows how a renderer request travels from [Wind][Wind] 🍃
through [Mountain][Mountain] ⛰️ and the [Vine][Vine] 🌿 protocol to
[Cocoon][Cocoon] 🦋 and back. The Tauri invoke transport is the default;
[Wind][Wind] 🍃 selects `Vine.RendererService` only for the `VinegRPC` and
`VinegRPCWeb` routes.

```mermaid
sequenceDiagram
    participant Wind as Wind gRPCChannelClient
    participant Mountain as Mountain gRPC Server
    participant Vine as Vine Protocol
    participant Cocoon as Cocoon Extension Host

    Wind->>Mountain: RendererService.Call (GenericRequest)
    Mountain->>Vine: dispatch renderer method
    Vine->>Cocoon: ProcessMountainRequest (GenericRequest)
    Cocoon->>Vine: GenericResponse
    Vine->>Mountain: decode response
    Mountain->>Wind: GenericResponse
```

**Communication patterns supported by [Vine][Vine] 🌿:**

- **Unary RPC** - Request/response for commands and queries.
- **Server streaming** - `RendererService.Watch` streams events filtered by
  `Method` to the renderer.
- **Bidirectional streaming** - `OpenChannelFromCocoon`,
  `OpenChannelFromMountain`, and `OpenStream` multiplex requests, notifications,
  responses, and cancels over one HTTP/2 stream.

`ProcessCocoonRequest`, `SendCocoonNotification`, `ProcessMountainRequest`, and
`SendMountainNotification` serve single round-trips. The multiplexer routes
responses by `correlation_id` and fans notifications out through a broadcast
channel so subscribers observe the same flow concurrently.

---

## Protocol Inventory 📊

| Item                                               | Count / Detail                                                                                                                                           |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Proto/Vine.proto` services                        | 3 (`MountainService`, `CocoonService`, `RendererService`)                                                                                                |
| `Proto/Vine.proto` RPCs                            | 13                                                                                                                                                       |
| `Proto/Vine.proto` messages / enums                | 182 / 3                                                                                                                                                  |
| `Configuration/Generated/Water.proto` `ExtHostRPC` | 172 shape-level RPCs                                                                                                                                     |
| Route matrix                                       | R1-R43; canonical presets and route profiles; 39 profiles, 13 overlays                                                                                   |
| Generated tree                                     | `Configuration/Generated/Water.proto`, `Configuration/Generated/RPC.rs`, `Configuration/Generated/Module.rs`                                              |

- `Configuration/Source/Protocol/` decodes the embedded `FileDescriptorSet` that
  `Configuration/Build.rs` emits to `OUT_DIR`. It walks the protobuf wire format
  directly, so the inventory it reports is an independent witness of the
  compiled schema.
- `Configuration/Source/WaterService.rs` includes the generated
  [Water][Water] 💧 bindings and the derived service dispatch file.
  `WaterService::Route` resolves the exact `ExtHostRPC/<Shape>` surface through
  the generated `WaterGenerated::RPC::Find` handler rows, returns
  `Status::not_found` for an unknown surface, returns `Status::invalid_argument`
  when the request's own surface disagrees with the method's surface, and
  otherwise answers with the row's provider outcome.
- `Configuration/Source/Boundary.rs` is the product-plane gate. It scans the
  source, build script, proto, and generated tree for forbidden references,
  forbidden dependencies, and facades; checks the generated tree against the
  typed `WaterEmitState` rows in `Target/Knowledge.redb`; and checks that every generated
  handler row matches a shape-level `rpc` in
  `Configuration/Generated/Water.proto`.

---

## Integration Points 🔌

| Connecting Element          | Direction       | Mechanism                                | Description                                                                                        |
| :-------------------------- | :-------------- | :--------------------------------------- | :------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Server          | tonic gRPC server                        | Hosts [Vine][Vine] 🌿 on `50051`; mounts `MountainService`, `CocoonService`, and `RendererService` |
| [**Cocoon**][Cocoon] 🦋     | Client + Server | Node.js `http2` + shared codec           | Calls [Mountain][Mountain] ⛰️ on `50051` and hosts `CocoonService` on `50052`                      |
| [**Air**][Air] 🪁           | Server + Client | tonic gRPC                               | Hosts `AirService` on `50053`; also connects back to [Mountain][Mountain] ⛰️                       |
| [**Wind**][Wind] 🍃         | Client          | shared codec (`NativeH2` / `ConnectWeb`) | Calls `Vine.RendererService` on the `VinegRPC` / `VinegRPCWeb` routes                              |

**Listening addresses:**

| Service                                 | Address       |
| :-------------------------------------- | :------------ |
| [Mountain][Mountain] ⛰️ [Vine][Vine] 🌿 | `[::1]:50051` |
| [Cocoon][Cocoon] 🦋 [Vine][Vine] 🌿     | `[::1]:50052` |
| [Air][Air] 🪁 [Vine][Vine] 🌿           | `[::1]:50053` |

- [**Mountain**][Mountain] ⛰️ validates both the [Mountain][Mountain] ⛰️ and
  [Cocoon][Cocoon] 🦋 addresses before binding, mounts the three services on one
  authenticated router with HTTP/1.1 and the gRPC-Web adapter, keeps the
  session-token interceptor and the 4 MB message cap, and serves through
  `Vine::Server::SpawnBindTask::Fn`. The [Cocoon][Cocoon] 🦋 address is
  validated and logged; [Cocoon][Cocoon] 🦋 starts its own server.
- [**Cocoon**][Cocoon] 🦋 binds its [Vine][Vine] 🌿 server on
  `127.0.0.1:${COCOON_GRPC_PORT || 50052}`, validates `x-vine-auth-token`
  against `VINE_AUTH_TOKEN`, and implements the four `Vine.CocoonService` RPCs.
  Its relay resolves [Mountain][Mountain] ⛰️'s address from
  `LAND_MOUNTAIN_GRPC`, or `MOUNTAIN_GRPC_HOST` / `MOUNTAIN_GRPC_PORT` (default
  `50051`).
- [**Air**][Air] 🪁 speaks [Vine][Vine] 🌿 through its own `AirService` in the
  [Air][Air] 🪁 Element.
- [**Wind**][Wind] 🍃 selects its `gRPCChannelClient` when
  `SelectTransport(Route).MainProcessService === "gRPCChannelClient"`
  (`Transport=VinegRPC|VinegRPCWeb`); the Tauri invoke transport stays the
  default.

---

## Configuration ⚙️

| Parameter | Value              | Description                                                                                                                                                                                                                                                                                                                                                                                           |
| :-------- | :----------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Transport | TCP loopback       | `[::1]` by default; route policy selects `Disabled`/`Loopback`/`Bridge`/`Remote`, requiring TLS and allowing non-loopback only on `Remote` routes                                                                                                                                                                                                                                                     |
| Security  | Session token auth | `VINE_AUTH_TOKEN` on the wire as `x-vine-auth-token`; optional TLS via `MOUNTAIN_ENABLE_TLS`, `MOUNTAIN_TLS_CERT`, `MOUNTAIN_TLS_KEY`, and `MOUNTAIN_TLS_CA`; token comparison is constant-time and the token is never logged                                                                                                                                                                         |
| Limits    | `Policy` ceilings  | `SpawnBindTask::Bind::Fn` enforces `MaxConnections` (100) and `ConnectionTimeout` (30 s) through `Server::ConnectionLimit::Limit::Fn`; the multiplexer enforces `MaxPendingRequests` (4096), `MaxReverseTasks` (64), and `SinkCapacity` (1024); `ConnectToSideCar` bounds each attempt by the remaining `ConnectBudget` (30 s); `SendRequest` uses `RequestTimeoutMs` (5000) when a caller passes `0` |

| Environment name                         | Meaning                                                                     |
| ---------------------------------------- | --------------------------------------------------------------------------- |
| `LandRoute`                              | Route preset (`Sidecar` by default)                                         |
| `LandProfile`                            | Build profile mapped through `Table::Profiles`                              |
| `LandShell`                              | Shell dimension                                                             |
| `LandWorkbench`                          | Workbench dimension                                                         |
| `LandExtensionHost`                      | Extension-host dimension                                                    |
| `LandTransport`                          | Renderer transport dimension                                                |
| `LandCompile`                            | Compile flavours (comma-separated)                                          |
| `VINE_AUTH_TOKEN`                        | Per-session shared secret; generated from 32 random bytes when absent       |
| `MOUNTAIN_ENABLE_TLS`                    | TLS switch (`1`/`true`/`yes`)                                               |
| `MOUNTAIN_TLS_CERT` / `MOUNTAIN_TLS_KEY` | Server certificate and private-key PEM paths                                |
| `MOUNTAIN_TLS_CA`                        | Optional client CA PEM path                                                 |
| `LAND_VINE_STREAMING`                    | Set to `1` to activate the multiplexer when the `multiplexer` feature is on |
| `LAND_DEV_LOG`                           | Tag filter for debug-only `dev_log!` output                                 |

Crate features: default `server` + `client`; `client` ([Air][Air] 🪁 and
[Cocoon][Cocoon] 🦋 Rust client); `multiplexer` (bidirectional envelope
multiplexer, enables `client`); `server` ([Mountain][Mountain] ⛰️ handler
scaffolding); `Water_Generated` (compiles `Configuration/Generated/Water.proto`
and the generated handler rows).

Addresses are listed in [Integration Points](#integration-points).

---

## Related Documentation 📖

- [Vine Architecture](./Architecture.md) - protocol layer diagrams, services,
  routes, and build details
- [Vine README](./README.md) - index, current shape, source map, and boundaries
- [InterComponentProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/InterComponentProtocol.md) -
  full protocol specification
- [Mountain](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) ⛰️ -
  `gRPC` server implementation
- [Cocoon](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md) 🦋 -
  `gRPC` client and server implementation

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Vine) |
[Report an Issue](https://github.com/CodeEditorLand/Vine/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
