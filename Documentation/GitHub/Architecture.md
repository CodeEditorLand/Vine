# [`Vine`][Vine] 🌿: `gRPC` Protocol Layer

[`Vine`][Vine] 🌿 is the `gRPC` protocol definition and communication
specification for the [`Land`][Land] 🏞️ ecosystem. [`Vine`][Vine] 🌿 defines the
strongly-typed IPC layer used for communication between:

- [`Mountain`][Mountain] ⛰️ (`Rust` backend) - `gRPC` server
- [`Cocoon`][Cocoon] 🦋 (`Node.js` extension host) - `gRPC` client and server
- [`Air`][Air] 🪁 (background daemon) - `gRPC` server and client
- [`Wind`][Wind] 🍃 (renderer bridge) - `gRPC` client for the `VinegRPC` /
  `VinegRPCWeb` routes

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [`protobuf`](#protobuf)
4. [Service Definitions](#service-definitions)
5. [Message Types](#message-types)
6. [Client Implementation](#client-implementation)
7. [Server Implementation](#server-implementation)
8. [Route and Security](#route-and-security)
9. [Port Allocation](#port-allocation)
10. [Code Building](#code-building)
11. [Shim Compatibility](#shim-compatibility)
12. [Related Documentation](#related-documentation)

---

## Overview 📋

[`Vine`][Vine] 🌿 defines the `gRPC` service contracts in `protobuf` (`.proto`)
files:

- These are the source of truth for inter-component communication
- `Rust` code is produced via `prost`/`tonic-prost-build` at compile time
- `TypeScript` uses the shared hand-written generic proto3 codec and gRPC
  framing module in [`Wind`][Wind] 🍃; there is no generated TypeScript proto
  tree

| Attribute       | Value                                                                                                 |
| --------------- | ----------------------------------------------------------------------------------------------------- |
| Language        | `protobuf` (`.proto`)                                                                                 |
| Rust impl       | `tonic` (server) + built `prost` types; `tonic-prost-build` at compile time                           |
| TypeScript impl | shared [`Wind`][Wind] 🍃 generic codec over `node:http2` / `fetch`                                    |
| Transport       | TCP loopback (`[::1]` by default); route policy selects `Disabled`, `Loopback`, `Bridge`, or `Remote` |
| Security        | Per-session token auth (`VINE_AUTH_TOKEN`) + optional TLS (`MOUNTAIN_ENABLE_TLS`)                     |

---

## Architecture 🏗️

[`Vine`][Vine] 🌿 is the protocol layer that enables inter-component
communication:

```text
                    +------------------------------------+
                    |            Vine Protocol            |
                    |  (gRPC service contracts in .proto) |
                    +-------+------------------------+----+
                            |                        |
              +-------------+             +----------+----------+
              |                                     |             |
              v                                     v             v
     +------------------+                +------------------+  +-----+
     | Mountain (Rust)  |                | Cocoon (Node.js) |  | Air |
     | gRPC Server      |<---gRPC------>| gRPC Client      |  |     |
     | (tonic)          |                | (shared Codec)   |  |     |
     +------------------+                +------------------+  +-----+
```

```mermaid
graph TB
    subgraph Vine["Vine gRPC Protocol Layer"]
        VINEPROTO["Proto/Vine.proto<br/>MountainService / CocoonService / RendererService"]
        PROTOCOLPROTO["Configuration/Generated/Protocol.proto<br/>Maintain Codegen Protocol ExtHostRPC entries"]
        AIRPROTO["Air.proto (Air Element)<br/>AirService"]
    end

    VINEPROTO -->|"tonic_prost_build"| RUST["OUT_DIR/vine.rs<br/>(tonic + prost)"]
    VINEPROTO -->|"FileDescriptorSet"| DESC["OUT_DIR/VineDescriptor.bin<br/>decoded by Protocol/"]
    PROTOCOLPROTO -->|"Protocol_Generated feature"| PROTOCOL["OUT_DIR/vine.protocol.rs<br/>+ vine.protocol.service.rs"]
    VINEPROTO -.->|"shared Wind codec"| TS["generic TS codec<br/>(node:http2 + fetch)"]
    AIRPROTO --> RUST

    MOUNTAIN_SRV["Mountain<br/>gRPC Server<br/>port 50051"] -->|"serves"| VINEPROTO
    COCOON_CLI["Cocoon<br/>gRPC Client"] -->|"consumes"| TS
    COCOON_SRV["Cocoon<br/>gRPC Server<br/>port 50052"] -->|"serves"| TS
    AIR_SRV["Air<br/>gRPC Server<br/>port 50053"] -->|"serves"| AIRPROTO
```

### Protocol Files 📋

| File                                     | Origin                                | Defines                                                                           |
| ---------------------------------------- | ------------------------------------- | --------------------------------------------------------------------------------- |
| `Proto/Vine.proto`                       | Source                                | Core [`Mountain`][Mountain] ⛰️<->[`Cocoon`][Cocoon] 🦋 and renderer gRPC services |
| `Configuration/Generated/Protocol.proto` | Generated (Maintain Codegen Protocol) | Generated `ExtHostRPC` service/method entries                                     |
| `Configuration/Generated/RPC.rs`         | Generated (Maintain Codegen Protocol) | Generated handler rows (`HANDLERS`) for the `ExtHostRPC` shapes                   |
| `Configuration/Generated/Module.rs`      | Generated (Maintain Codegen Protocol) | Generated module for the Maintain Codegen Protocol tree                           |
| [Proto/Air.proto][AirProto]              | Source in the [`Air`][Air] 🪁 Element | `AirService` background daemon services                                           |

---

## `protobuf` 📋

### `Proto/Vine.proto` 🌐

`Proto/Vine.proto` is `proto3` in package [`Vine`][Vine] 🌿 with three services,
13 RPCs, 182 messages, and 3 enums:

```protobuf
syntax = "proto3";
package Vine;

service MountainService {
  rpc ProcessCocoonRequest(GenericRequest) returns (GenericResponse);
  rpc SendCocoonNotification(GenericNotification) returns (Empty);
  rpc CancelOperation(CancelOperationRequest) returns (Empty);
  rpc OpenChannelFromCocoon(stream Envelope) returns (stream Envelope);
}

service CocoonService {
  rpc ProcessMountainRequest(GenericRequest) returns (GenericResponse);
  rpc SendMountainNotification(GenericNotification) returns (Empty);
  rpc CancelOperation(CancelOperationRequest) returns (Empty);
  rpc OpenChannelFromMountain(stream Envelope) returns (stream Envelope);
}

service RendererService {
  rpc Call(GenericRequest) returns (GenericResponse);
  rpc Notify(GenericNotification) returns (Empty);
  rpc Cancel(CancelOperationRequest) returns (Empty);
  rpc OpenStream(stream Envelope) returns (stream Envelope);
  rpc Watch(GenericNotification) returns (stream Envelope);
}

message Empty {}
message Envelope { ... }
message GenericRequest { ... }
message GenericResponse { ... }
message GenericNotification { ... }
message RPCError { ... }
message CancelOperationRequest { ... }
```

---

## Service Definitions 🌐

### `MountainService` ([`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️) 🌐

| RPC                      | Direction                                          | Purpose                     |
| ------------------------ | -------------------------------------------------- | --------------------------- |
| `ProcessCocoonRequest`   | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | Generic request-response    |
| `SendCocoonNotification` | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | Fire-and-forget event       |
| `CancelOperation`        | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | Cancel an in-flight request |
| `OpenChannelFromCocoon`  | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | Multiplexed stream          |

### `CocoonService` ([`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋) 🌐

| RPC                        | Direction                                          | Purpose                      |
| -------------------------- | -------------------------------------------------- | ---------------------------- |
| `ProcessMountainRequest`   | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Generic request-response     |
| `SendMountainNotification` | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Fire-and-forget notification |
| `CancelOperation`          | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Cancel an in-flight request  |
| `OpenChannelFromMountain`  | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Multiplexed stream           |

### `RendererService` (`Renderer` -> [`Mountain`][Mountain] ⛰️) 🌐

| RPC          | Direction                                | Purpose                                                        |
| ------------ | ---------------------------------------- | -------------------------------------------------------------- |
| `Call`       | `Renderer` -> [`Mountain`][Mountain] ⛰️  | Generic request-response                                       |
| `Notify`     | `Renderer` -> [`Mountain`][Mountain] ⛰️  | Fire-and-forget notification                                   |
| `Cancel`     | `Renderer` -> [`Mountain`][Mountain] ⛰️  | Cancel an in-flight request by `RequestIdentifier`             |
| `OpenStream` | `Renderer` <-> [`Mountain`][Mountain] ⛰️ | Bidirectional multiplexed `Envelope` channel                   |
| `Watch`      | [`Mountain`][Mountain] ⛰️ -> `Renderer`  | Server-streaming event subscription; `Method` filters channels |

`MountainService` and `CocoonService` expose four generic RPCs each, and
`RendererService` exposes five. `MainContext` methods travel through
`ProcessMountainRequest`/`OpenChannelFromMountain`; [`Wind`][Wind] 🍃's
`gRPCChannelClient` selects `RendererService` only for
`Transport=VinegRPC|VinegRPCWeb`, while the Tauri invoke transport stays the
default.

[`Air`][Air] 🪁 speaks [`Vine`][Vine] 🌿 via its own `AirService` (see
[Air.proto][AirProto]) on port `50053`.

Streaming (`OpenChannelFromMountain` / `OpenChannelFromCocoon` / `OpenStream`)
multiplexes concurrent requests, notifications, responses, and cancels over one
HTTP/2 stream. Unary RPCs serve single round-trips.

```mermaid
sequenceDiagram
    participant C as Cocoon
    participant M as Mountain
    C->>M: ProcessCocoonRequest
    alt success
        M-->>C: GenericResponse
    else error
        M-->>C: GenericResponse with RPCError
    end
    loop notification fan-out
        M-->>C: SendMountainNotification
    end
```

---

## Message Types 📊

### Generic Envelope 📦

```protobuf
message Envelope {
  oneof payload {
    GenericNotification notification = 1;
    GenericRequest request = 2;
    GenericResponse response = 3;
    CancelOperationRequest cancel = 4;
  }
  uint64 ChannelID = 5;
}

message GenericRequest {
  uint64 RequestIdentifier = 1;
  string Method = 2;
  bytes Parameter = 3;
}

message GenericResponse {
  uint64 RequestIdentifier = 1;
  bytes Result = 2;
  optional RPCError error = 3;
}

message GenericNotification {
  string Method = 1;
  bytes Parameter = 2;
}

message RPCError {
  int32 Code = 1;
  string Message = 2;
  bytes Data = 3;
}

message CancelOperationRequest {
  uint64 RequestIdentifierToCancel = 1;
}
```

### Initialize 📦

```protobuf
message InitExtensionHostRequest {
  repeated WorkspaceFolder WorkSpaceFolders = 1;
  map<string, string> Configuration = 2;
  string WorkspaceID = 3;
}
```

### Commands 💻

```protobuf
message ExecuteCommandRequest {
  string CommandID = 1;
  repeated Argument Arguments = 2;
}

message ExecuteCommandResponse {
  oneof Result {
    bytes Value = 1;
    RPCError Error = 2;
  }
}

message RegisterCommandRequest {
  string CommandID = 1;
  string ExtensionID = 2;
  string Title = 3;
}
```

### Language Features 🧩

```protobuf
message ProvideHoverRequest {
  URI URI = 1;
  Position Position = 2;
  uint32 ProviderHandle = 3;
}

message ProvideHoverResponse {
  string Markdown = 1;
  Range Range = 2;
}
```

### File System 📁

```protobuf
message StatRequest {
  URI URI = 1;
}

message StatResponse {
  bool IsFile = 1;
  bool IsDirectory = 2;
  uint64 Size = 3;
  uint64 Mtime = 4;
}
```

---

## Client Implementation 💻

`Configuration/Source/Client/` provides the Rust client-side wrappers:

| Category     | Modules                                                                     |
| ------------ | --------------------------------------------------------------------------- |
| `Connection` | Pool connect/disconnect with backoff, boot readiness checks, health summary |
| `Lifecycle`  | Shutdown flag and subscriber count                                          |
| `Dispatch`   | Request/notification dispatch and notification broadcast                    |
| `Contract`   | Endpoint and notification frame types                                       |
| `State`      | Shared client state                                                         |

`ConnectToSideCar` retries within the 30-second `ConnectBudget` (each attempt
bounded by what remains), and `SendRequest` bounds unary calls by a timeout
(default `5000` ms). `MarkShutdown` makes post-shutdown sends fail.

`Configuration/Source/Host.rs` is the embedder-facing seam: `VineHost`,
`ApplicationStateAccess`, and `RendererEmitter` are the traits an embedder
implements so [`Vine`][Vine] 🌿's notification handlers can reach application
state, emit renderer events, and re-enter the IPC bus through the shared
`Common::Workbench::IPC::Provider::IPCProviderTrait`.

[`Cocoon`][Cocoon] 🦋's gRPC client is [Protocol/Relay.ts][CocoonRelay] and its
server is [Protocol/Server.ts][CocoonServer]; both use `node:http2` and the
shared generic codec [Transport/Codec.ts][WindCodec] in the [`Wind`][Wind] 🍃
Element. There is no `@grpc/grpc-js` client or generated TypeScript proto tree:

```typescript
import {
	DecodeGenericResponse,
	EncodeGenericRequest,
	Frame,
	Unframe,
} from "@codeeditorland/wind/Target/Transport/Codec.js";

const Request = Frame(
	EncodeGenericRequest({
		Method: "extensionHostMessage",
		Parameter,
		RequestIdentifier,
	}),
);
// write Request on the node:http2 stream, then Unframe/DecodeGenericResponse
```

[`Wind`][Wind] 🍃's renderer client
[gRPCChannelClient.ts][WindgRPCChannelClient] speaks `Vine.RendererService` over
the same codec (`NativeH2` for Node, `ConnectWeb` for Browser/Tauri webviews).

---

## Server Implementation 💻

`Configuration/Source/Server/` holds the server-side gRPC scaffolding every
embedder shares:

| Module                                                       | Purpose                                                   |
| ------------------------------------------------------------ | --------------------------------------------------------- |
| `Constants`                                                  | Port, connection, and message-size views of `Policy`      |
| `ConnectionLimit`                                            | Connection ceiling and admission timeout                  |
| `ValidateSocketAddress`                                      | Address pre-flight (length, parse, loopback)              |
| `SpawnBindTask`                                              | Route bind assertion + connection limit around a listener |
| `SpawnBindTaskWithShutdown`                                  | Bind helper with a shutdown handle                        |
| `Notification`                                               | Server-side notification handler tree                     |
| `Configuration/Source/Server/Security/SessionInterceptor.rs` | Token and peer admission for every mounted service        |

[`Mountain`][Mountain] ⛰️ mounts `MountainService`, `CocoonService`, and
`RendererService` on one authenticated router in its
[Vine/Server/Initialize.rs][MountainVineServerInitialize]. The router accepts
HTTP/1.1 and installs the gRPC-Web adapter, keeps the session-token interceptor
and the 4 MB message cap on every mounted service, and binds through
`Vine::Server::SpawnBindTask::Fn`, which applies `Route::Guard::Assert_Bind` and
`ConnectionLimit::Limit::Fn`.

```rust
#[tonic::async_trait]
impl renderer_service_server::RendererService for RendererService {
    async fn call(&self, request: Request<GenericRequest>) -> Result<Response<GenericResponse>, Status> {
        // decode GenericRequest, validate, dispatch through the shared seam
    }
    // notify, cancel, open_stream and watch are the other four generic RPCs
}
```

---

## Route and Security 🛡️

`Configuration/Source/Route/` resolves one route record from the environment
into a transport and security policy:

```mermaid
graph LR
    ENV["LandRoute / LandProfile<br/>+ dimensions"] --> REC["Route::Record"]
    REC --> POL["Route::Policy<br/>Transport / RequireToken / TLS / LoopbackOnly"]
    POL --> GUARD["Route::Guard<br/>Allows_Bind / Allows_Peer / Assert_Bind / Require_TLS"]
    GUARD --> SRV["Server::SpawnBindTask"]
    GUARD --> CLI["Client connect"]
```

| Transport  | Meaning                                                                                                                            |
| ---------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `Disabled` | [`Vine`][Vine] 🌿 gRPC is not in the route path                                                                                    |
| `Loopback` | gRPC over loopback (Sidecar, IPC, static, embedded, headless, multi-window, workspace, host, portable, offline, hot-reload, smoke) |
| `Bridge`   | Generic `ProcessCocoonRequest` envelope hop (R24 NodeBridge)                                                                       |
| `Remote`   | Non-loopback gRPC (R12/R20/R28/R38); requires TLS                                                                                  |

`Table::Routes` is a const-fn derived view over `Common::Domain::Route::Routes`:
52 numbered/variant descriptors (`R1`-`R50` plus two `R24` variants) and 35
named rows (23 route presets plus 12 route aliases), 87 rows in canonical order.
`Table::Profiles` and `Table::Overlays` mirror the build profile and
`.env.Land.*` overlay tables (47 profiles, 25 presets (23 named

- 2 extra), 17 overlays). `Route::Guard` allows loopback addresses always, and
  non-loopback only for a `Remote` policy with `TLS=Required`.

| Environment name    | Meaning                                        |
| ------------------- | ---------------------------------------------- |
| `LandRoute`         | Route preset (`Sidecar` by default)            |
| `LandProfile`       | Build profile mapped through `Table::Profiles` |
| `LandShell`         | Shell dimension                                |
| `LandWorkbench`     | Workbench dimension                            |
| `LandExtensionHost` | Extension-host dimension                       |
| `LandTransport`     | Renderer transport dimension                   |
| `LandCompile`       | Compile flavours (comma-separated)             |

The default route record is `Route=Sidecar`, `Shell=Tauri`, `Workbench=Static`,
`ExtensionHost=CocoonNode`, `Transport=TauriIPC`,
`Compile=[Static, ExtensionHost]`.

`Configuration/Source/Security/` owns session auth and transport security:

| Setting            | Value / Env name                     | Behavior                                                                                                                |
| ------------------ | ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| Session token      | `VINE_AUTH_TOKEN`                    | Read when present and non-empty; otherwise generated from 32 random bytes (64 lowercase hex) and cached for the process |
| Token metadata key | `x-vine-auth-token`                  | Attached to every client request                                                                                        |
| Token comparison   | `Security::Token::TokensMatch`       | Constant-time; tokens are never logged, formatted, or included in errors                                                |
| Loopback assertion | `Security::Loopback::AssertLoopback` | Refuses a non-loopback bind before a listener is created                                                                |
| TLS switch         | `MOUNTAIN_ENABLE_TLS`                | `1`/`true`/`yes` enables TLS on servers and clients                                                                     |
| Server certificate | `MOUNTAIN_TLS_CERT`                  | PEM path read when TLS is enabled                                                                                       |
| Server private key | `MOUNTAIN_TLS_KEY`                   | PEM path read when TLS is enabled                                                                                       |
| Client CA          | `MOUNTAIN_TLS_CA`                    | Optional PEM CA path used by clients to verify the server certificate                                                   |

`Configuration/Source/Policy/` is the one home for process-wide transport
values:

| Policy value         | Default |
| -------------------- | ------- |
| `MaxConnections`     | `100`   |
| `ConnectionTimeout`  | `30 s`  |
| `MaxMessageBytes`    | `4 MB`  |
| `RequestTimeoutMs`   | `5000`  |
| `ConnectBudget`      | `30 s`  |
| `MaxPendingRequests` | `4096`  |
| `MaxReverseTasks`    | `64`    |
| `SinkCapacity`       | `1024`  |

`Configuration/Source/Multiplexer/` is the bidirectional streaming path. It is
activated when `LAND_VINE_STREAMING=1` and the `multiplexer` feature are on. It
keeps one bidirectional HTTP/2 stream per sidecar, routes responses to pending
`oneshot` senders, fans notifications out to subscribers, dispatches reverse-RPC
requests, and settles pending requests on `Cancel`. It does not retry: every
failure is a typed `Delivery`, and only `NotAdmitted`/`NotSent` mean the frame
never left.

The crate features are:

| Feature              | Effect                                                                                                         |
| -------------------- | -------------------------------------------------------------------------------------------------------------- |
| `server`, `client`   | Default; server scaffolding and client wrappers                                                                |
| `multiplexer`        | Bidirectional envelope multiplexer (enables `client`)                                                          |
| `Protocol_Generated` | Compiles the Maintain Codegen Protocol `Configuration/Generated/Protocol.proto` and the generated handler rows |

---

## Port Allocation ⚙️

| Service                                     | Port  | Default address | Components                                                      |
| ------------------------------------------- | ----- | --------------- | --------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ [`Vine`][Vine] 🌿 | 50051 | `[::1]:50051`   | [`Mountain`][Mountain] (server), [`Cocoon`][Cocoon] 🦋 (client) |
| [`Cocoon`][Cocoon] 🦋 [`Vine`][Vine] 🌿     | 50052 | `[::1]:50052`   | [`Cocoon`][Cocoon] (server), [`Mountain`][Mountain] ⛰️ (client) |
| [`Air`][Air] 🪁 [`Vine`][Vine] 🌿           | 50053 | `[::1]:50053`   | [`Air`][Air] (server)                                           |

The ports and addresses are defaults declared in
`Configuration/Source/Policy/Endpoint/`; a caller may bind another port, and
route policy may refuse a non-loopback override.

```mermaid
graph TB
    P51["50051<br/>Mountain Vine server<br/>Cocoon to Mountain"]
    P52["50052<br/>Cocoon Vine server<br/>Mountain callbacks"]
    P53["50053<br/>Air Vine server<br/>Mountain and external"]
```

---

## Code Building ⚙️

```mermaid
graph LR
    PROTO["Proto/Vine.proto"] --> BS["Configuration/Build.rs<br/>tonic_prost_build"]
    BS --> RS["OUT_DIR/vine.rs<br/>included by Generated.rs"]
    BS --> DESC["OUT_DIR/VineDescriptor.bin<br/>read by Protocol/"]
    PROTO -.-> TS["Wind generic TS codec"]
    TS --> COCOON["Cocoon Protocol/Relay.ts + Server.ts"]
    TS --> WIND["Wind gRPCChannelClient.ts"]
    MAINTAIN["Maintain Codegen Protocol"] --> PROTOCOL["Configuration/Generated/Protocol.proto"]
    PROTOCOL --> WBS["Configuration/Build.rs<br/>Protocol_Generated"]
    WBS --> WRS["OUT_DIR/vine.protocol.rs<br/>+ vine.protocol.service.rs"]
```

### `Rust` (compile-time via `Configuration/Build.rs`) ⚙️

`Configuration/Build.rs` compiles `Proto/Vine.proto` with `tonic_prost_build`
and writes the generated Rust bindings (messages, clients, and servers, included
by `Configuration/Source/Generated.rs`) and the protocol descriptor (the
`FileDescriptorSet`, read by `Configuration/Source/Protocol/`) into `OUT_DIR`.

```rust
// Configuration/Build.rs (Vine)
tonic_prost_build::configure()
    .build_server(true)
    .build_client(true)
    .out_dir(&OutDir)
    .file_descriptor_set_path(OutDir.join("VineDescriptor.bin"))
    .compile_well_known_types(true)
    .compile_protos(&["Proto/Vine.proto"], &["Proto"])?;
```

Under the `Protocol_Generated` feature, the build script also compiles the
Maintain Codegen Protocol output `Configuration/Generated/Protocol.proto`
without default trait bodies, writing the generated bindings (messages and the
`ExtHostRPC` server trait, included by
`Configuration/Source/ProtocolService/Generated.rs`) into `OUT_DIR`, then
derives the `vine.protocol.service.rs` dispatch file from the generated trait:
one `ExtHostRpc` method per generated RPC, keyed by the exact
`ExtHostRPC/<Shape>` surface, each dispatching to `ProtocolService::Route`.

### `TypeScript` (shared generic codec) ⚙️

There is no TypeScript proto codegen step. The [`Wind`][Wind] 🍃 Element's
[Transport/Codec.ts][WindCodec] is the one hand-written proto3 codec and gRPC
framing module for the generic `Proto/Vine.proto` messages; it compiles to the
[`Wind`][Wind] 🍃 package's transport codec output and is imported by
[`Cocoon`][Cocoon] 🦋's relay and server and by [`Wind`][Wind] 🍃's
`gRPCChannelClient`. The generated `Configuration/Generated/Protocol.proto`
carries 172 shape-level `ExtHostRPC` RPCs.

### Binary and Tests 🧪

`Configuration/Source/Bin/DescriptorMain.rs` is the `DescriptorMain` binary
entry. Its verb surface is `Export --Out <path>`, which writes the protocol
descriptor as a JSON document (`Configuration/Source/CLI/`).

[`Vine`][Vine] 🌿 keeps its own test gate script `Test/Run.sh`; it runs the gate
targets with `--features Protocol_Generated`, the multiplexer library tests, the
library tests, and the default and all-features builds.

---

## Shim Compatibility 🔌

| Low-Level Shim                                 | Coverage Shim                      |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the [`Land`][Land] 🏞️ deep-shim interception system. The
> shim intercepts VS Code engine events at both the JavaScript prototype level
> (orange) and the application service level (blue). Gated behind `TierShim` env
> var (default: `None` - zero overhead). See the [Shim documentation][Shim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📖

- [Vine DeepDive][DeepDive] - module-by-module walkthrough and data flow
- [Vine README][README] - index, current shape, source map, and boundaries
- [Mountain][MountainArchitecture] ⛰️ - `gRPC` server implementation
- [Cocoon][CocoonArchitecture] 🦋 - `gRPC` client and server implementation
- [Air][AirArchitecture] 🪁 - Background daemon (`gRPC` server and client)
- [Grove][GroveArchitecture] 🌳 - WASM host (`gRPC` consumer)
- [InterComponentProtocol][InterComponentProtocol] - Full protocol specification

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Vine) |
[Report an Issue](https://github.com/CodeEditorLand/Vine/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[AirArchitecture]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[AirProto]: https://github.com/CodeEditorLand/Air/blob/Current/Proto/Air.proto
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[CocoonArchitecture]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[CocoonRelay]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Relay.ts
[CocoonServer]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Server.ts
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
[GroveArchitecture]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/Architecture.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[MountainArchitecture]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[MountainVineServerInitialize]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Vine/Server/Initialize.rs
[README]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[WindCodec]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/Transport/Codec.ts
[WindgRPCChannelClient]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/Service/gRPCChannelClient.ts
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
