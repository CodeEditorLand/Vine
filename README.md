<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Vine" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Vine?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Vine?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Vine?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Vine" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Vine?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Vine?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Vine?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Vine" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Vine?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Vine?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Vine?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Vine" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Vine/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Vine/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Vine/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Vine**][Vine] 🌿

**Plane / Owner** - Product plane, owner [`Vine`][Vine] 🌿: consumes
Maintain-generated protocol contracts (`Configuration/Generated/`); never reads
`Research/Keys`, driver crates or `Research/` artifacts; boundary audited by
`Boundary` (`MaintainBoundary` / `ElementBoundary` gates).

The `gRPC` Protocol Layer for [`Land`][Land] 🏞️ 🌿

> **Every component in [`Land`][Land] 🏞️ talks to every other component through
> a well-defined, strongly-typed schema. That schema is [`Vine`][Vine] 🌿.**

_"One `.proto` file. Every service. Type safety from compile time to wire."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Vine/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Vine.svg)](https://crates.io/crates/Vine)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.vine.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Limits](#limits)
11. [Compatibility](#compatibility)
12. [API Reference](#api-reference)
13. [Related Documentation](#related-documentation)
14. [License](#license)
15. [Changelog](#changelog)
16. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[`Vine`][Vine] 🌿 is the communication layer for the [`Land`][Land] 🏞️ Code
Editor. It defines how every component talks to every other component - what
messages they can send, what responses they expect, and how data streams between
them.

All IPC in [`Land`][Land] 🏞️ is defined in a single file: `Proto/Vine.proto`. It
declares three services and **13 RPC methods** (4 on `MountainService`, 4
generic envelope RPCs on `CocoonService`, 5 generic renderer RPCs on
`RendererService`), **182 messages** and **3 enums**. `Configuration/Build.rs`
compiles it with `tonic-prost-build` into `OUT_DIR`: `vine.rs` (messages,
clients and server traits), which `Configuration/Source/Generated.rs` includes,
and `VineDescriptor.bin` (the `FileDescriptorSet`), which
`Configuration/Source/Protocol.rs` decodes. The `DescriptorMain` binary
publishes that descriptor as a plain JSON document, so another Element can
consume the protocol without parsing `.proto` text. [`Cocoon`][Cocoon] 🦋 and
[`Wind`][Wind] 🍃 speak the same messages through the shared [`Wind`][Wind] 🍃
generic proto3 codec; there is no generated TypeScript proto tree.

The components that speak [`Vine`][Vine] 🌿: [`Mountain`][Mountain] ⛰️ (the
`Rust` backend), [`Cocoon`][Cocoon] 🦋 (the `Node.js` extension host),
[`Air`][Air] 🪁 (the background daemon), and [`Wind`][Wind] 🍃 (the renderer
bridge). [`Mountain`][Mountain] ⛰️ mounts `MountainService`, `CocoonService`,
and `RendererService` on one authenticated router; [`Cocoon`][Cocoon] 🦋 serves
`CocoonService` on `50052`; [`Air`][Air] 🪁 serves `AirService` on `50053`;
[`Wind`][Wind] 🍃 selects `RendererService` for the `VinegRPC` / `VinegRPCWeb`
routes.

[`Vine`][Vine] 🌿 is what keeps the editor's parts in sync. The UI, the native
backend and the extension host exchange commands, state updates and
notifications over one typed channel. Streaming carries progress and events
without extra connections.

Because every service is generated from one contract, a change on one side of
the editor cannot silently break the other.

```mermaid
graph TB
    PROTO["Proto/Vine.proto<br/>single contract source"]
    BUILD["Configuration/Build.rs<br/>tonic-prost-build"]
    RS["OUT_DIR/vine.rs<br/>types and stubs"]
    GEN["Configuration/Source/Generated.rs<br/>include!(OUT_DIR/vine.rs)"]
    DESC["Configuration/Source/Protocol.rs<br/>FileDescriptorSet reader"]
    CLI["Configuration/Source/Client.rs<br/>pool and dispatch"]
    SRV["Configuration/Source/Server.rs<br/>bind and handlers"]
    MX["Configuration/Source/Multiplexer.rs<br/>streaming envelope"]
    ROUTE["Configuration/Source/Route.rs<br/>route policy"]
    SEC["Configuration/Source/Security.rs<br/>token, loopback, TLS"]
    PROTO --> BUILD
    BUILD --> RS
    BUILD --> DESC
    RS --> GEN
    GEN --> CLI
    GEN --> SRV
    CLI --> MX
    SRV --> MX
    ROUTE --> CLI
    ROUTE --> SRV
    SEC --> CLI
    SEC --> SRV
```

[`Vine`][Vine] 🌿 is engineered to:

1. **Centralize Protocol Contracts** - One `.proto` file is the sole authority
   for every `gRPC` service, message, and streaming envelope in the
   [`Land`][Land] 🏞️ ecosystem.
2. **Build Type-Safe Bindings** - `prost`-backed `Rust` code is produced at
   build time from `Proto/Vine.proto` into `OUT_DIR`, giving every consumer
   compile-time guarantees against wire-format drift.
3. **Publish the Descriptor** - `Protocol` reads the compiled descriptor
   independently of the generator and `DescriptorMain` writes it as JSON, so
   another Element can consume one authority as one artifact.
4. **Provide Runtime Scaffolding** - Client connection pools, server bind
   helpers, notification handler dispatch trees, route and security policy, and
   a bidirectional envelope multiplexer ship as `cargo` features.
5. **Support Multiple Embedders** - The `VineHost` trait abstracts the embedder
   runtime so a single handler tree works against any host that implements the
   seam.

---

## Key Features 🔐

- **Single-Source Protocol.**

    Every `gRPC` contract lives in `Proto/Vine.proto`, the canonical
    specification for `MountainService` (4 RPCs), `CocoonService` (4 generic
    envelope RPCs) and `RendererService` (5 generic renderer RPCs): 3 services,
    13 RPC methods, 182 messages and 3 enums. `Configuration/Build.rs` feeds
    this file to `tonic-prost-build`.

- **Build-Time Bindings.**

    The build script writes `vine.rs` and `VineDescriptor.bin` into `OUT_DIR`
    and refuses to write into the source tree.
    `Configuration/Source/Generated.rs` includes `OUT_DIR/vine.rs` under the
    stable `Vine::Generated` path, so there is no tracked generated directory
    and consumers never name a build directory.

- **Descriptor Witness.**

    `Configuration/Source/Protocol.rs` decodes the `FileDescriptorSet` directly
    instead of depending on the same generator that produced it. The inventory
    it reports (services, methods, streaming directions, resolved type
    references) is an independent witness: if `prost` changed how it names or
    lays out a method, the tests would fail.
    `Configuration/Source/Bin/DescriptorMain.rs` writes that descriptor as a
    dependency-free JSON document
    (`cargo run -p Vine --bin DescriptorMain -- Export --Out <OutPath>`).

- **Feature-Gated Runtime.**

    The crate is split into optional features so consumers compile only what
    they need: `client` (connection pool, request dispatch, health checks),
    `server` (bind helpers, notification handler tree), and `multiplexer`
    (bidirectional streaming over a single HTTP/2 connection). `default` enables
    `server` and `client`; `multiplexer = ["client"]` because the multiplexer
    calls the client paths unconditionally. `Protocol_Generated` (off by
    default) gates `ProtocolGenerated` (`Configuration/Generated/Module.rs`) and
    `ProtocolService`, whose tree is written by Maintain Codegen Protocol, so a
    missing or stale generated tree never breaks a plain build. Test binaries
    declare `required-features` (`ProtocolService` -> `Protocol_Generated`,
    `Security` -> `server`, `Integration` -> `client` + `server`), so a narrowed
    build skips rather than fails on unavailable targets. No runtime source path
    reaches into sibling Elements; cross-Element reads live only in parity
    tests.

- **Embedder-Agnostic Handler Tree.**

    `Configuration/Source/Host.rs` holds the `VineHost` trait plus
    `ApplicationStateAccess` and `RendererEmitter` as one contract;
    `VineHost::HostVineHost::IPCProvider` returns the shared
    `Common::Workbench::IPC::Provider::IPCProviderTrait`. Notification handlers
    operate on `&dyn VineHost`, so the same handler tree works in
    [`Mountain`][Mountain] ⛰️ (`Tauri` renderer dispatch) or any embedder
    implementing the seam. Every handler file lives under
    `Configuration/Source/Server/Notification/`.

- **Client Connection Pool.**

    `SIDECAR_CLIENTS` and `CONNECTION_METADATA` are `bbtree::BBTreeMap` statics
    in `Configuration/Source/Client/State/Shared/Registry/` (`SideCarClients`,
    `ConnectionMetadataMap`), so parallel LSP `SendRequest` lookups do not
    serialize on a single global lock. `ConnectToSideCar` retries up to
    `Attempt::Const` (ten) times with exponential backoff, each attempt bounded
    by what remains of `Policy::Transport::ConnectBudget::Const`;
    `TryConnectSingle` tunes h2, `Endpoint` parses scheme and authority once, a
    generation counter keeps stale completions from updating a live connection,
    and `MarkShutdown` refuses post-shutdown sends.

- **Structured Error Types.**

    `VineError` enumerates every failure mode with recoverability predicates and
    `tonic::Status` mapping. `Delivery` names whether a frame was admitted or
    provably not sent. `Error::Classification` decides from the gRPC code
    whether a status is evidence about the transport or about the call.

- **One Declaration of Transport Values.**

    `Configuration/Source/Policy.rs` (with its `Capacity`, `Endpoint`, and
    `Transport` modules) is the single home for the request timeout (`5_000`
    ms), the message ceiling (4 MB), the connect budget (30 s), the multiplexer
    sink capacity (1024), pending-request and reverse-task ceilings (4096 / 64),
    the connection ceiling (100) and the loopback ports (50051 / 50052 / 50053).
    `Configuration/Source/Library.rs` constants and `Server::Constants` are
    views of it. `Server::SpawnBindTask::Bind::Fn` enforces the connection
    ceiling and its admission timeout through
    `Server::ConnectionLimit::Limit::Fn`; the multiplexer enforces the sink,
    pending and reverse-task ceilings.

- **Bidirectional Multiplexer.**

    `Configuration/Source/Multiplexer.rs` runs one bidirectional h2 stream per
    sidecar. Inbound notifications fan out to the process-wide broadcast.
    Responses route to pending `oneshot` senders. Reverse-RPC requests dispatch
    to the installed handler. `Cancel` settles the matching pending request. It
    activates only when `LAND_VINE_STREAMING=1` and the `multiplexer` feature
    are both on. `SendRequest` and `SendNotification` fall through to unary when
    the stream attempt was provably not sent.

- **Route-Aware Security.**

    `Configuration/Source/Route.rs` resolves `LandRoute` / `LandProfile` into a
    transport and security policy (`Disabled`, `Loopback`, `Bridge`, `Remote`),
    and `Configuration/Source/Security.rs` owns the per-session token, the
    loopback assertion, and optional TLS helpers. `Remote` allows a non-loopback
    bind only with `TLS=Required`; the `Loopback` policy requires the session
    token.

- **Representation Transfers.**

    `Configuration/Source/Transfer.rs` declares the wire-to-value transfers
    [`Vine`][Vine] 🌿 carries: `Uint64` canonical decimal strings, `Envelope`
    payload/length/size, `Stat` typed `StatResponse` Schema descriptor rows
    (field, absent and obligation rows) and `Bytes` round-trips, with
    `TransferError` naming what a transfer refused.

- **Alias Lexicon.**

    `Configuration/Source/Template.rs` is [`Vine`][Vine] 🌿's `V!` lexicon: the
    notification alias shapes (handle casts, the resource-state array fallback,
    the three-way `Alias3_*` forms, delivery errors and RPC error formatting)
    that let camelCase and snake_case spellings name the same field once.

```mermaid
graph LR
    CRATE["Vine crate"]
    CLIENT["client<br/>pool, dispatch, health"]
    SERVER["server<br/>bind, handler tree"]
    MUX["multiplexer<br/>bidirectional stream"]
    HOST["VineHost trait<br/>embedder seam"]
    ROUTE["route<br/>policy resolution"]
    SEC["security<br/>token, loopback, TLS"]
    CRATE --- CLIENT
    CRATE --- SERVER
    CRATE --- MUX
    CRATE --- ROUTE
    CRATE --- SEC
    SERVER --- HOST
    MUX -. enables .-> CLIENT
```

---

## Core Architecture Principles 🏗️

| Principle                     | Description                                                                                                                                                    | Key Components                                                                                                                    |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| **Single Authority**          | One `.proto` file defines every contract: 3 services, 13 RPC methods, 182 messages, 3 enums. No duplication, no drift.                                         | `Proto/Vine.proto`, `Configuration/Source/Generated.rs`, `Configuration/Build.rs`                                                 |
| **Type Safety**               | `prost`-built code ensures every message, RPC, and streaming frame matches the proto schema at compile time.                                                   | `Configuration/Source/Generated.rs`, `tonic-prost-build`                                                                          |
| **Independent Witness**       | `Protocol` decodes the compiled `FileDescriptorSet` itself and `DescriptorMain` publishes it as JSON, so a generator change becomes a disagreement.            | `Configuration/Source/Protocol.rs`, `Configuration/Source/Bin/DescriptorMain.rs`                                                  |
| **Transport Agnosticism**     | The `VineHost` trait and `tonic`'s transport layer abstract the network substrate. Local `[::1]` or remote - same handler tree.                                | `VineHost` trait, `tonic` `Server`/`Channel`                                                                                      |
| **Route-Aware Security**      | `LandRoute` / `LandProfile` select `Disabled`, `Loopback`, `Bridge`, or `Remote`; `Remote` requires TLS, and the `Loopback` policy requires the session token. | `Configuration/Source/Route.rs`, `Configuration/Source/Security.rs`, `Configuration/Source/Server/Security/SessionInterceptor.rs` |
| **Composability**             | Each feature module (`client`, `server`, `multiplexer`) compiles independently so consumers pay only for what they use.                                        | `Cargo.toml` features, `Configuration/Source/Client.rs`, `Configuration/Source/Server.rs`, `Configuration/Source/Multiplexer.rs`  |
| **One Declaration of Values** | Timeouts, ceilings, ports and addresses are declared once in `Policy`; every other constant is a view of it.                                                   | `Configuration/Source/Policy.rs`, `Configuration/Source/Library.rs`, `Configuration/Source/Server/Constants.rs`                   |
| **Explicit Refusal**          | An oversized message, a bad endpoint, a send after shutdown, a non-canonical `uint64` and a build that writes into the source tree are each refused by name.   | `Client::Dispatch::SendRequest`, `Client::Contract::Endpoint`, `Transfer`, `Configuration/Build.rs`                               |

---

## System Architecture 🗺️

```mermaid
graph LR
    classDef vine     fill:#e8ffe8,stroke:#27ae60,stroke-width:2px,color:#0a3a0a;
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef cocoon   fill:#d0d8ff,stroke:#4a6fa5,stroke-width:2px,color:#001050;
    classDef air      fill:#fff0d0,stroke:#e67e22,stroke-width:2px,color:#4a2a00;
    classDef wind     fill:#d0f0f5,stroke:#16a085,stroke-width:2px,color:#003a30;
    classDef proto    fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;

    subgraph PROTO["Proto/Vine.proto - Contract Definition"]
        direction TB
        MountainSvc["MountainService<br/>ProcessCocoonRequest<br/>SendCocoonNotification<br/>CancelOperation<br/>OpenChannelFromCocoon (streaming)"]:::proto
        CocoonSvc["CocoonService<br/>4 generic RPCs - ProcessMountainRequest<br/>SendMountainNotification<br/>CancelOperation<br/>OpenChannelFromMountain (streaming)"]:::proto
        RendererSvc["RendererService<br/>5 generic RPCs - Call<br/>Notify<br/>Cancel<br/>OpenStream<br/>Watch"]:::proto
    end

    subgraph VINE["Vine - Crate"]
        direction TB
        Build["Configuration/Build.rs - tonic-prost-build into OUT_DIR"]:::vine
        Gen["Configuration/Source/Generated.rs - include!(OUT_DIR/vine.rs)"]:::vine
        Protocol["Configuration/Source/Protocol.rs - descriptor witness"]:::vine
        Policy["Configuration/Source/Policy.rs - ports, timeouts, ceilings"]:::vine
        Route["Configuration/Source/Route.rs - route policy"]:::vine
        Security["Configuration/Source/Security.rs - token, loopback, TLS"]:::vine
        Client["Configuration/Source/Client.rs - pool, dispatch, health checks"]:::vine
        Server["Configuration/Source/Server.rs - bind helpers, notification handler tree"]:::vine
        Multiplexer["Configuration/Source/Multiplexer.rs - bidirectional streaming envelope"]:::vine
        HostTrait["Configuration/Source/Host.rs - VineHost embedder seam"]:::vine

        Build --> Gen
        Build --> Protocol
        Gen --- Client
        Gen --- Server
        Client --- Multiplexer
        Server --- Multiplexer
        Server --- HostTrait
        Policy --- Client
        Policy --- Server
        Route --- Client
        Route --- Server
        Security --- Client
        Security --- Server
    end

    subgraph MOUNTAIN["Mountain"]
        VineServer["Vine gRPC Server (tonic)<br/>hosts MountainService + CocoonService + RendererService on 50051"]:::mountain
    end

    subgraph COCOON["Cocoon"]
        gRPCClient["Protocol/Relay.ts - Mountain client over shared Wind Codec"]:::cocoon
        gRPCServer["Protocol/Server.ts - CocoonService impl on 50052"]:::cocoon
    end

    subgraph AIR["Air"]
        AirServer["AirService gRPC server on 50053"]:::air
    end

    subgraph WIND["Wind"]
        WindClient["gRPCChannelClient.ts - RendererService client over shared Wind Codec"]:::wind
    end

    MountainSvc -.defines.-> VineServer
    CocoonSvc -.defines.-> gRPCServer
    RendererSvc -.defines.-> VineServer
    VineServer <-- bidirectional gRPC :50051 --> gRPCClient
    VineServer -- gRPC :50052 --> gRPCServer
    VineServer -- gRPC :50053 --> AirServer
    WindClient -- gRPC :50051 --> VineServer
    VineServer -- cargo dep --> VINE
```

**Connection paths:**

| Path                                              | Protocol                       | Use Case                                                                  |
| ------------------------------------------------- | ------------------------------ | ------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ → [`Cocoon`][Cocoon] 🦋 | `gRPC` on port 50052           | Backend-to-extension-host dispatch (`CocoonService`)                      |
| [`Cocoon`][Cocoon] 🦋 → [`Mountain`][Mountain] ⛰️ | `gRPC` on port 50051           | Extension invocation of editor operations (`MountainService`)             |
| `Renderer` → [`Mountain`][Mountain] ⛰️            | `gRPC` on port 50051           | Renderer traffic (`RendererService`: Call/Notify/Cancel/OpenStream/Watch) |
| [`Mountain`][Mountain] ⛰️ → [`Air`][Air] 🪁       | `gRPC` on port 50053           | Editor-to-daemon service calls (`AirService`)                             |
| Multiplexer stream                                | HTTP/2 bidirectional streaming | Concurrent dispatch over one connection (`LAND_VINE_STREAMING=1`)         |

---

## Key Components 🧩

| Component             | Path                                                         | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| --------------------- | ------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Proto Definition      | `Proto/Vine.proto`                                           | Canonical `gRPC` contract: `MountainService` (4 RPCs) + `CocoonService` (4 generic envelope RPCs) + `RendererService` (5 generic renderer RPCs), 182 messages, 3 enums                                                                                                                                                                                                                                                                                                                                                                                                             |
| Build Script          | `Configuration/Build.rs`                                     | `tonic-prost-build` into `OUT_DIR`: `vine.rs`, `VineDescriptor.bin`; under `Protocol_Generated` also `vine.protocol.rs` + `vine.protocol.service.rs` (generated trait dispatch); never writes into the source tree                                                                                                                                                                                                                                                                                                                                                                 |
| Derived Bindings      | `Configuration/Source/Generated.rs`                          | `include!(concat!(env!("OUT_DIR"), "/vine.rs"))` under the stable `Vine::Generated` path                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Generated Contract    | `Configuration/Generated/`                                   | Maintain Codegen Protocol output: `Protocol.proto` (172 shape-level `ExtHostRPC` `rpc` entries), `RPC.rs` (172 `ExtHostRPC/*` handler rows), `Module.rs`                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Protocol Service      | `Configuration/Source/ProtocolService.rs`                    | `ProtocolService::Route` resolves `ProtocolGenerated::RPC::Find(Surface)` and answers `Outcome(Provider, Surface)`; generated trait impl dispatches every rpc. Modules under `Configuration/Source/ProtocolService/` (`Generated`, `Outcome`, `Route`)                                                                                                                                                                                                                                                                                                                             |
| Boundary Gate         | `Configuration/Source/Boundary.rs`                           | `Vine::Boundary::{Report, Check}`: product-plane scan, generated-tree markers, `README.md` Product plane, proto↔rows parity; categories `Check`, `Inspect`, `Report`, `Rule`, `Scan`, `Summary`                                                                                                                                                                                                                                                                                                                                                                                    |
| Route Policy          | `Configuration/Source/Route.rs`                              | `LandRoute*` / `LandProfile` record → `Policy` (`Transport` Disabled/Loopback/Bridge/Remote, `TLS` Optional/Required, token, loopback rule); `Table::Routes` is a derived const-fn view over `Common::Domain::Route::Routes` (R1-R50 plus two R24 variants; 52 numbered/variant + 35 named = 87 rows) and maps the canonical presets and route profile names; `Table::Profiles` maps 47 profiles, `Table::Overlays` maps 17 overlays; categories `Environment` and `Security`                                                                                                                                       |
| Security              | `Configuration/Source/Security.rs`                           | Session token (`VINE_AUTH_TOKEN`, `x-vine-auth-token`, constant-time comparison), loopback assertion, and optional TLS helpers (`MOUNTAIN_ENABLE_TLS`, `MOUNTAIN_TLS_CERT`, `MOUNTAIN_TLS_KEY`, `MOUNTAIN_TLS_CA`); modules `Env`, `Loopback`, `TLS`, `Token`                                                                                                                                                                                                                                                                                                                      |
| Library Root          | `Configuration/Source/Library.rs`                            | Crate root: module index plus `ProtocolVersion`, `DefaultMaxMessageSize`, `DefaultRequestTimeoutMs`, default addresses (views of `Policy`)                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Assembly              | `Configuration/Source/Assembly.rs`                           | `Compositional::Element_Assembly!`: materials `Protocol`, `Client`, `Server`, `Policy`; requires `socket`, provides `protocol`                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Template              | `Configuration/Source/Template.rs`                           | The `V!` lexicon: [`Vine`][Vine] 🌿's notification alias shapes (`Alias_Handle`, `Alias_Value`, `Alias3_*`, delivery and RPC shapes)                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Descriptor Witness    | `Configuration/Source/Protocol.rs`                           | Independent `FileDescriptorSet` reader: `Artifact`, `Contract`, `Decode`, `Query` modules                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Descriptor Binary     | `Configuration/Source/Bin/DescriptorMain.rs`                 | `DescriptorMain Export --Out <OutPath>`: writes the descriptor as dependency-free JSON; parser and dispatch live under `Configuration/Source/CLI/` (`Root`, `Run`, `Verb`, `Version`)                                                                                                                                                                                                                                                                                                                                                                                              |
| Policy                | `Configuration/Source/Policy.rs`                             | `RequestTimeoutMs`, `MaxMessageBytes`, `ConnectBudget`, `ConnectionTimeout`, `SinkCapacity`, `MaxPendingRequests`, `MaxReverseTasks`, `MaxConnections`, ports and addresses via `Capacity`, `Endpoint`, `Transport`                                                                                                                                                                                                                                                                                                                                                                |
| Host Seam             | `Configuration/Source/Host.rs`                               | `VineHost`, `ApplicationStateAccess`, `RendererEmitter` - the one contract embedders implement (`Configuration/Source/Host/`); the IPC provider trait is `Common::Workbench::IPC::Provider::IPCProviderTrait`                                                                                                                                                                                                                                                                                                                                                                      |
| Error Types           | `Configuration/Source/Error.rs`                              | `VineError` with recoverability predicates and `tonic::Status` mapping, `Delivery`, `Classification`, `Result`                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Transfers             | `Configuration/Source/Transfer.rs`                           | `TransferError` plus `Bytes`, `Envelope`, `Stat`, `Uint64` representation transfers                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| Client Module         | `Configuration/Source/Client.rs`                             | Module index for the `client` feature: categories `Connection`, `Contract`, `Dispatch`, `Lifecycle`, `State`                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Client Pool           | `Configuration/Source/Client/State/Shared.rs`                | Shared client state: `SIDECAR_CLIENTS` and `CONNECTION_METADATA` (`Configuration/Source/Client/State/Shared/Registry/`), generations, health, message-size validation, retry and backoff limits                                                                                                                                                                                                                                                                                                                                                                                    |
| Connect / Disconnect  | `Configuration/Source/Client/Connection/ConnectToSideCar.rs` | `ConnectToSideCar::Fn` (up to ten attempts, backoff, each bounded by the remaining `ConnectBudget`), `DisconnectFromSideCar::Fn`, `TryConnectSingle`, `CheckSideCarHealth`, `WaitForClientConnection`                                                                                                                                                                                                                                                                                                                                                                              |
| SendRequest           | `Configuration/Source/Client/Dispatch/SendRequest.rs`        | `Fn(SideCarIdentifier, Method, Parameters, TimeoutMilliseconds)` (4 args) and `Cancellable::Fn` with a watch signal                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| SendNotification      | `Configuration/Source/Client/Dispatch/SendNotification.rs`   | Fire-and-forget notification dispatch with broadcast fan-out and streaming fast path                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Server Module         | `Configuration/Source/Server.rs`                             | Module index for the `server` feature                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Server Bind Helpers   | `Configuration/Source/Server/SpawnBindTask.rs`               | `SpawnBindTask::Fn`, `SpawnBindTaskWithShutdown`, `ValidateSocketAddress::Fn` / `FnScoped`; `Bind` applies the route bind policy and wraps the listener with `ConnectionLimit::Limit`                                                                                                                                                                                                                                                                                                                                                                                              |
| Server Connection Cap | `Configuration/Source/Server/ConnectionLimit.rs`             | `ConnectionLimit::{Limit, Incoming, LimitedConnection}`: semaphore-bounded accept stream with `MaxConnections` and `ConnectionTimeout`; preserves `TcpConnectInfo` peer info through the wrapper                                                                                                                                                                                                                                                                                                                                                                                   |
| Server Constants      | `Configuration/Source/Server/Constants.rs`                   | Views of `Policy` for bind sites: ports, `MaxConnections`, `ConnectionTimeout`, `MaxMessageSize`; `SpawnBindTask::Bind::Fn` applies the first two through `ConnectionLimit`                                                                                                                                                                                                                                                                                                                                                                                                        |
| Session Interceptor   | `Configuration/Source/Server/Security/SessionInterceptor.rs` | Token and peer admission for every mounted service (`FromPolicy`, `FromSession`, `New`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Notification Handlers | `Configuration/Source/Server/Notification.rs`                | Handler module map plus `Configuration/Source/Server/Notification/` per-file handlers and `Configuration/Source/Server/Notification/Support.rs` (`Batch`, `Queue`, `RelayToSky`, `UnregisterByHandle`)                                                                                                                                                                                                                                                                                                                                                                             |
| Multiplexer           | `Configuration/Source/Multiplexer.rs`                        | One bidirectional h2 stream per sidecar: pending requests, reverse RPCs, notification fan-out, `Cancel`; categories `Core` and `State`                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| DevLog                | `Configuration/Source/DevLog.rs`                             | Tag-gated, debug-only logging (`LAND_DEV_LOG`); `Enabled`, `Now`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Element Card          | `Source/Template.rs`                                         | The Element index card: emoji `🌿` plus repository link                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Assembly Test         | `Test/Assembly.rs`                                           | `Compositional::Element_Assembly_Test!(Vine, "Vine")` - the assembly graph must fold and validate                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Boundary Test         | `Test/Boundary.rs`                                           | Boundary helper tests plus live tree state: product-plane scan, generated-tree markers, `README.md` Product plane, proto↔rows parity, `DebugLifecycle` prefix stripping                                                                                                                                                                                                                                                                                                                                                                                                            |
| Protocol Service Test | `Test/ProtocolService.rs`                                    | `Protocol_Generated`: outcome model, unknown surface `not_found`, surface mismatch `invalid_argument`, row provider outcome, generated trait dispatch                                                                                                                                                                                                                                                                                                                                                                                                                              |
| RPC Sync Test         | `Test/RPCSync.rs`                                            | Shared `DIGEST` + `COUNT` of `Configuration/Generated/RPC.rs` equal [`Mountain`][Mountain] ⛰️'s `Element/Mountain/Configuration/Generated/Surface/RPC.rs` (172 rows)                                                                                                                                                                                                                                                                                                                                                                                                               |
| Security Test         | `Test/Security.rs`                                           | Real tonic `MountainService` loopback server with `SessionInterceptor`: token accept/refuse, explicit token, missing peer, policy parity across `Disabled`/`Loopback`/`Bridge`/`Remote`, [`Cocoon`][Cocoon] 🦋 TS env/header literal parity, consumer helper parity                                                                                                                                                                                                                                                                                                                |
| Route Test            | `Test/Route.rs`                                              | `LandRoute*` / `LandProfile` record → policy, R1-R50 plus two R24 variants (52 route descriptors), 25 presets (23 named + 2 extra), 47 profiles, 17 overlays, Disabled/Loopback/Bridge/Remote selection, R19/R23 static disabled-route pins, every profile via `LandProfile` env, bind/peer/TLS rules, policy self-consistency, Remote TLS-env bind rules, source-table sync, [`Mountain`][Mountain] env-name parity, [`Cocoon`][Cocoon] 🦋 `RoutePolicies` parity, [`Wind`][Wind] 🍃 `RouteCatalog` R1-R50 parity, `VinegRPCWeb` policy mapping, four-way route vocabulary parity |
| Integration Test      | `Test/Integration.rs`                                        | `MountainService` + `CocoonService` on one authenticated router, [`Vine`][Vine] 🌿 client pool roundtrip, oversized payload refusal, loopback-policy interceptor over live loopback peer, TLS roundtrip with rcgen cert + `ServerTLSFromEnv`/`ClientTLSFromEnv` + token, client pool roundtrip over TLS under `Remote`, `SpawnBindTaskWithShutdown` serving through `ConnectionLimit`, `RendererService` surface and streams with token                                                                                                                                            |
| Gate Test             | `Test/Gate.rs`                                               | `Test/Run.sh` runs `--test` for every `[[test]]` target in `Cargo.toml`, the multiplexer library tests, `--features Protocol_Generated`, `--lib`, `cargo check -p Vine --offline` and `--all-features`; chain script is named `Run.sh` (ShellAllowlist) with the POSIX sh shebang                                                                                                                                                                                                                                                                                                  |
| Gate Chain            | `Test/Run.sh`                                                | Runs all [`Vine`][Vine] 🌿 gate targets (`Assembly`, `Boundary`, `Gate`, `Integration`, `Route`, `RPCSync`, `Security`, `ProtocolService` under `--features Protocol_Generated`), multiplexer library tests (`--no-default-features --features multiplexer`), library tests, default-feature build and all-features build from the Land workspace root; one receipt line per gate, non-zero on first failure                                                                                                                                                                       |

---

## Project Structure 🗺️

```text
Element/Vine/
├── Proto/
│   └── Vine.proto                    # Canonical gRPC contract: 3 services, 13 RPCs, 182 messages, 3 enums
├── Configuration/
│   ├── Build.rs                      # tonic-prost-build into OUT_DIR: vine.rs + VineDescriptor.bin (+ Protocol_Generated dispatch)
│   ├── Generated/                    # Maintain Codegen Protocol output: Protocol.proto, RPC.rs, Module.rs
│   └── Source/                       # Vine crate root (rlib), path = Configuration/Source/Library.rs
│       ├── Library.rs                # Module index + protocol constants (views of Policy)
│       ├── Assembly.rs               # Compositional::Element_Assembly!: Protocol, Client, Server, Policy
│       ├── Boundary.rs               # Product-plane boundary gate (Check, Inspect, Report, Rule, Scan, Summary)
│       ├── CLI.rs                    # DescriptorMain parser and dispatch (Root, Run, Verb, Version)
│       ├── Route.rs                  # Route-aware gRPC transport/security policy (LandRoute* record → Policy)
│       ├── Security.rs               # Session token, loopback assertion, optional TLS (Env, Loopback, TLS, Token)
│       ├── ProtocolService.rs           # Generated ExtHostRpc dispatch (Generated, Outcome, Route)
│       ├── Template.rs               # V! lexicon: notification alias shapes
│       ├── DevLog.rs                 # Tag-gated, debug-only logging (Enabled, Now)
│       ├── Error.rs                  # VineError, Delivery, Classification, Result
│       ├── Generated.rs              # include!(OUT_DIR/vine.rs)
│       ├── Host.rs                   # VineHost, ApplicationStateAccess, RendererEmitter
│       ├── Policy.rs                 # RequestTimeoutMs, MaxMessageBytes, ceilings, ports and addresses
│       ├── Protocol.rs               # FileDescriptorSet reader (Artifact, Contract, Decode, Query)
│       ├── Transfer.rs               # TransferError + Bytes, Envelope, Stat, Uint64
│       ├── Bin/
│       │   └── DescriptorMain.rs     # Writes the descriptor as a dependency-free JSON document
│       ├── Client.rs                 # client feature: module index
│       ├── Client/
│       │   ├── Connection/           # ConnectToSideCar, DisconnectFromSideCar, TryConnectSingle, health, wait
│       │   ├── Contract/             # Endpoint, NotificationFrame
│       │   ├── Dispatch/             # SendRequest, SendNotification, PublishNotification, SubscribeNotifications
│       │   ├── Lifecycle/            # MarkShutdown, IsShuttingDown, SubscriberCount
│       │   └── State/                # Shared (registry, limits, retry, shutdown, operations)
│       ├── Server.rs                 # server feature: module index
│       ├── Server/
│       │   ├── Constants.rs          # Views of Policy for bind sites
│       │   ├── ConnectionLimit.rs    # Bounded accept stream: MaxConnections + ConnectionTimeout
│       │   ├── ValidateSocketAddress.rs
│       │   ├── SpawnBindTask.rs
│       │   ├── SpawnBindTaskWithShutdown.rs
│       │   ├── Security/             # SessionInterceptor
│       │   ├── Notification.rs       # Handler module map
│       │   └── Notification/         # Per-file handlers, Support/ (Batch, Queue, RelayToSky, UnregisterByHandle)
│       └── Multiplexer.rs            # multiplexer feature: bidirectional envelope (Core, State)
├── Source/
│   └── Template.rs                   # Element index card (emoji + repository link)
├── Test/
│   ├── Assembly.rs                   # Element assembly declaration test
│   ├── Boundary.rs                   # Product-plane boundary gate test
│   ├── ProtocolService.rs               # Generated ExtHostRpc dispatch test (Protocol_Generated)
│   ├── RPCSync.rs                    # Shared RPC handler row digest sync with Mountain
│   ├── Security.rs                   # End-to-end gRPC auth test (server interceptor + client token)
│   ├── Route.rs                      # Route-aware transport/security policy tests
│   ├── Integration.rs                # End-to-end gRPC tests (Mountain/Cocoon/client pool/TLS)
│   ├── Gate.rs                       # Gate-chain structure test (target coverage, allowlist, shebang)
│   ├── Run.sh                        # Vine gate chain (all gate targets, lib tests, build)
│   └── <Target>/                     # Per-leaf test modules for each target
├── Documentation/
│   └── GitHub/
│       ├── README.md                 # Index, current shape, source map, boundaries
│       ├── Architecture.md           # Protocol specification and module structure
│       └── DeepDive.md               # In-depth technical details
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

[`Vine`][Vine] 🌿 is the `gRPC` contract layer that wires every
[`Land`][Land] 🏞️ component together. It is not the implementation - it is the
specification and the shared runtime that all implementations conform to:

| Component                 | Role                                                                                                       | Port  | Consumes [`Vine`][Vine] 🌿                              |
| ------------------------- | ---------------------------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | Desktop shell; mounts `MountainService` (4 RPCs), `CocoonService` (4), `RendererService` (5) on one router | 50051 | `server` + `client` + `multiplexer` features            |
| [`Cocoon`][Cocoon] 🦋     | `Node.js` extension host; hosts `CocoonService` (4 generic RPCs)                                           | 50052 | shared [`Wind`][Wind] 🍃 Codec (`node:http2`)           |
| [`Air`][Air] 🪁           | Background daemon; hosts `AirService`                                                                      | 50053 | `Vine::Server` scaffolding (default features)           |
| [`Wind`][Wind] 🍃         | Renderer bridge; calls `RendererService` on `VinegRPC` / `VinegRPCWeb`                                     | 50051 | shared [`Wind`][Wind] Codec (`NativeH2` / `ConnectWeb`) |

[`Vine`][Vine] 🌿 is part of the [`Land`][Land] 🏞️ networking/IPC connectivity
stack alongside [`Air`][Air] 🪁 (background daemon, hosts `AirService` on
port 50053) and [`Mist`][Mist] 🌫️ (DNS isolation, used by [`Air`][Air] 🪁's HTTP
client).

The `VineHost` trait abstracts the embedder runtime so a single notification
handler tree works across all consumers. [`Mountain`][Mountain] ⛰️ implements
`VineHost` with a `Tauri` renderer emitter; the handler tree works for any
embedder that implements the seam. The `client` feature gives every consumer a
connection pool, health checks, and exponential-backoff reconnect - all driven
by the same `Proto/Vine.proto` contract.

### Integration 🔗

| Consumer                    | How [`Vine`][Vine] 🌿 is Used                                                                                                                                                                                           |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Mounts `MountainService`, `CocoonService`, and `RendererService` on 50051 and consumes `server`, `client`, and `multiplexer`; implements `VineHost` with `Tauri` renderer dispatch; compiles `Generated` from `OUT_DIR` |
| [**Cocoon**][Cocoon] 🦋     | `Node.js` extension host; hosts `CocoonService` on 50052; its client/server use the shared `@codeeditorland/wind` `Element/Wind/Source/Transport/Codec.ts` over `node:http2`                                            |
| [**Air**][Air] 🪁           | Hosts `AirService` on 50053 using [`Vine`][Vine] 🌿's server scaffolding (`Vine::Server`, `SessionInterceptor`, `SpawnBindTaskWithShutdown`)                                                                            |
| [**Wind**][Wind] 🍃 🌬️      | Calls `Vine.RendererService` on the `VinegRPC` / `VinegRPCWeb` routes through the shared [`Wind`][Wind] codec (`NativeH2` / `ConnectWeb`)                                                                               |
| [**Maintain**][Maintain] 💪🏻 | Owns the build/update/format CLI; collects `Source/Template.rs` for the Element index card                                                                                                                              |

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85 or later (the workspace `rust-version`; edition 2024)
- `protobuf` compiler (`protoc`) on `PATH` for the build script

### Build 📦

```bash
cd Element/Vine
cargo build -p Vine
```

```mermaid
graph LR
    PREREQ["Rust 1.85+<br/>edition 2024"] --> BUILD["cargo build -p Vine"]
    BUILD --> FEAT["--all-features<br/>or feature set"]
    FEAT --> LIB["use Vine as a library"]
```

### Build with Features 📦

```bash
# All features enabled
cargo build -p Vine --all-features

# Server only (for embedders hosting a Vine service)
cargo build -p Vine --no-default-features --features server

# Client only (for embedders calling Vine services)
cargo build -p Vine --no-default-features --features client

# With bidirectional multiplexer (enables client)
cargo build -p Vine --features server,multiplexer
```

### Available Features ⚙️

| Feature              | Default           | Description                                                                                                                                                          |
| -------------------- | ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `default`            | -                 | Enables `server` and `client`                                                                                                                                        |
| `server`             | Yes (via default) | Server-side `gRPC` handler scaffolding ([`Mountain`][Mountain] ⛰️ and [`Air`][Air] 🪁 consume this)                                                                  |
| `client`             | Yes (via default) | Client-side `gRPC` stubs, connection pool and dispatch ([`Mountain`][Mountain] ⛰️ consumes this)                                                                     |
| `multiplexer`        | No                | Bidirectional envelope multiplexer; enables `client` because the module calls client paths unconditionally. Runtime activation also requires `LAND_VINE_STREAMING=1` |
| `Protocol_Generated` | No                | Compiles `Configuration/Generated/Protocol.proto` and the generated handler rows (`ProtocolGenerated`, `ProtocolService`)                                            |

### Test 🧪

```bash
# Run the Element assembly declaration test
cargo test -p Vine --test Assembly

# Run the crate suite
cargo test -p Vine

# Run the Element gate chain from the Land workspace root
sh Element/Vine/Test/Run.sh

# Run with logging
RUST_LOG=debug cargo test
```

### As a Library 📦

```rust
use Vine::{
    Client::{Connection::ConnectToSideCar, Dispatch::{SendNotification, SendRequest}},
    Error::VineError::ErrorVineError as VineError,
    Generated::mountain_service_server::MountainServiceServer,
    Server::{Constants, SpawnBindTask, ValidateSocketAddress},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Server-side: bind a Vine service
    let Address = ValidateSocketAddress::Fn("[::1]:50051", "MountainService")?;
    let Service = MyMountainServiceImpl::new(state);
    let Wrapped = MountainServiceServer::new(Service)
        .max_decoding_message_size(Constants::MaxMessageSize::Const);
    let Router = tonic::transport::Server::builder().add_service(Wrapped);
    SpawnBindTask::Fn("MountainService".to_string(), Address, Router);

    // Client-side: connect and dispatch (timeout 0 uses Policy::Transport::RequestTimeoutMs::Const)
    ConnectToSideCar::Fn("cocoon-main".to_string(), "[::1]:50052".to_string()).await?;
    SendRequest::Fn("cocoon-main", "some-method".to_string(), payload, 0).await?;
    Ok(())
}
```

Publish the compiled descriptor as JSON for another Element:

```sh
cargo run -p Vine --bin DescriptorMain -- Export --Out <OutPath>
```

### Key Dependencies 🧩

| Crate                      | Purpose                                                                                 |
| -------------------------- | --------------------------------------------------------------------------------------- |
| `tonic`, `tonic-prost`     | `gRPC` server/client runtime and protobuf codec                                         |
| `prost`                    | Message types generated from `Proto/Vine.proto`                                         |
| `tonic-prost-build`        | Build-time codegen and `FileDescriptorSet` emission into `OUT_DIR`                      |
| `tokio`, `tokio-stream`    | Async runtime, `watch` cancellation, `mpsc`/`oneshot` channels for the multiplexer      |
| `bbtree`                   | Concurrent `BBTreeMap` for `SIDECAR_CLIENTS` and `CONNECTION_METADATA`                  |
| `parking_lot`              | Low-overhead mutexes around the client and multiplexer registries                       |
| `serde_json`               | JSON payloads carried inside `GenericRequest` / `GenericResponse`                       |
| `thiserror`                | `VineError`, `Delivery`, `TransferError`                                                |
| `ring`, `subtle`           | Token generation (`SystemRandom`) and constant-time token comparison (`ConstantTimeEq`) |
| `http`                     | URI parsing and the HTTP/2 transport types                                              |
| `futures`, `futures-util`  | Stream adapters for the bidirectional envelope                                          |
| `Lexeme`                   | The `L!` macro behind `Configuration/Source/Template.rs`'s `V!` lexicon                 |
| `Compositional`, `Hosted`  | `Element_Assembly!`, assembly model, and `CLI_Main!` / code rendering                   |
| `lazy_static`, `once_cell` | Process-wide statics and one-time cancellation signals                                  |

---

## Security 🔒

[`Vine`][Vine] 🌿 owns the session-auth and transport-security scaffolding that
every embedder mounts:

| Layer                   | Mechanism                                                                                                                                                                                                                                                           |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Session token**       | `VINE_AUTH_TOKEN` carries the per-session shared secret; when absent it is generated from 32 random bytes (64 lowercase hex) and cached for the process. Sent as `x-vine-auth-token` and compared in constant time; never logged, formatted, or included in errors. |
| **Loopback assertion**  | `Security::Loopback::AssertLoopback` refuses a non-loopback bind before a listener is created; `Route::Guard::Allows_Bind` / `Allows_Peer` gate bind and peer admission.                                                                                            |
| **Optional TLS**        | `MOUNTAIN_ENABLE_TLS` (`1`/`true`/`yes`) enables TLS; `MOUNTAIN_TLS_CERT` and `MOUNTAIN_TLS_KEY` name the server PEM paths; `MOUNTAIN_TLS_CA` is the optional client CA path.                                                                                       |
| **Session interceptor** | `Configuration/Source/Server/Security/SessionInterceptor.rs` enforces token and peer admission for every mounted service.                                                                                                                                           |
| **Route policy**        | `LandRoute` / `LandProfile` select `Disabled`, `Loopback`, `Bridge`, or `Remote`; `Remote` allows non-loopback only with `TLS=Required`.                                                                                                                            |
| **Message validation**  | `ValidateSocketAddress` pre-flight checks; `Client::Contract::Endpoint` parses scheme and authority once; `Policy::Transport::MaxMessageBytes::Const` (4 MB) bounds every envelope.                                                                                 |
| **Type safety**         | `prost`-built code ensures every message conforms to the proto schema at compile time.                                                                                                                                                                              |
| **Feature isolation**   | Each `cargo` feature (`client`, `server`, `multiplexer`) compiles independently - embedders only compile what they use.                                                                                                                                             |
| **Bounded state**       | `Policy` ceilings: 4096 pending multiplexed requests, 64 concurrent reverse-RPC tasks, 100 connections, 1024-frame sink capacity.                                                                                                                                   |
| **Descriptor witness**  | `Protocol` decodes the compiled descriptor independently; a generator change that renames or reshapes a method shows up as a test failure.                                                                                                                          |

For extension sandboxing, see [`Grove`][Grove] 🌳. For renderer isolation, see
[`Mountain`][Mountain] ⛰️.

---

## Limits 🚧

- [`Vine`][Vine] 🌿 owns the proto contract, generated Rust bindings, route
  policy, and security scaffolding; the server-side gRPC-Web/CORS adapter and
  renderer endpoint/token injection live in [`Mountain`][Mountain] ⛰️
  (`Element/Mountain/Configuration/Source/Vine/Server/gRPCWeb.rs`,
  `Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/WindowBuild.rs`).
- `ConnectWeb` is binary gRPC-Web only (`application/grpc-web-text` is refused
  with 415 by [`Mountain`][Mountain] ⛰️'s adapter); its `OpenStream` fallback
  uses unary `Call` plus `Watch`.
- A browser-shell route without [`Mountain`][Mountain] ⛰️'s Tauri window needs
  an external preload/host config to supply `LAND_MOUNTAIN_GRPC` /
  `VINE_AUTH_TOKEN`.
- The tests exercise real tonic loopback servers and generated certificates; no
  live WebView-to-Mountain gRPC round trip is exercised here.

---

## Compatibility 🔌

[`Vine`][Vine] 🌿 is designed to be compatible with:

| Target                    | Integration                                                                                                                            |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | Mounts `MountainService`, `CocoonService`, and `RendererService`; implements `VineHost` with `Tauri` renderer dispatch                 |
| [`Cocoon`][Cocoon] 🦋     | Shared [`Wind`][Wind] 🍃 `Element/Wind/Source/Transport/Codec.ts` over `node:http2` speaks `MountainService` and hosts `CocoonService` |
| [`Air`][Air] 🪁           | Hosts `AirService` on 50053 using [`Vine`][Vine] 🌿's server scaffolding                                                               |
| [`Wind`][Wind] 🍃         | Calls `Vine.RendererService` through the shared [`Wind`][Wind] codec (`NativeH2` / `ConnectWeb`)                                       |
| `tonic`                   | Built on `tonic` 0.x / `prost` - any `tonic`-compatible `gRPC` client can speak [`Vine`][Vine] 🌿                                      |

### Shim Compatibility 🔌

[`Vine`][Vine] 🌿 is a `Rust` crate and ships no shim code. The
[`Land`][Land] 🏞️ deep-shim interception system runs in the JavaScript embedders
that speak [`Vine`][Vine] 🌿 - the extension host and the workbench - so a shim
decision crosses [`Vine`][Vine] 🌿 only as a message on `CocoonService`. The
shim is gated behind the `TierShim` env var (default: `None` - zero overhead).
See the
[Shim documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Shim.md).

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.vine.editor.land/)** 📖
- [Architecture](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md) -
  full protocol specification and module structure

---

## Related Documentation 📖

- [Deep Dive](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth technical details
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Vine/tree/Current/CHANGELOG.md) -
  version history
- [Security Policy](https://github.com/CodeEditorLand/Vine/security/policy) -
  security policy
- [**Mountain**][Mountain] ⛰️ - `gRPC` server host -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Cocoon**][Cocoon] 🦋 - `gRPC` client host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Air**][Air] 🪁 - background daemon hosting `AirService` on port 50053 -
  [GitHub](https://github.com/CodeEditorLand/Air)
- [**Wind**][Wind] 🍃 🌬️ - renderer bridge speaking `RendererService` -
  [GitHub](https://github.com/CodeEditorLand/Wind)
- [**Grove**][Grove] 🌳 - `Rust`/`WASM` extension host -
  [GitHub](https://github.com/CodeEditorLand/Grove)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the [`LICENSE`](https://github.com/CodeEditorLand/Vine/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Vine/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Vine) |
[Report an Issue](https://github.com/CodeEditorLand/Vine/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
