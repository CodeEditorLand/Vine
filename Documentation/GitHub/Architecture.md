# `Vine`: `gRPC` Protocol Layer

`Vine` is the `gRPC` protocol definition and communication specification for the
`Land` ecosystem. `Vine` defines the strongly-typed IPC layer used for
communication between:

- `Mountain` (`Rust` backend) - `gRPC` server
- `Cocoon` (`Node.js` extension host) - `gRPC` client
- `Air` (background daemon) - `gRPC` client

---

## Table of Contents

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [`protobuf`](#protobuf)
4. [Service Definitions](#service-definitions)
5. [Message Types](#message-types)
6. [Client Implementation](#client-implementation)
7. [Server Implementation](#server-implementation)
8. [Port Allocation](#port-allocation)
9. [Code Building](#code-building)
10. [Related Documentation](#related-documentation)

---

```mermaid
graph TB
    subgraph Vine["Vine gRPC Protocol Layer"]
        VINEPROTO["Vine.proto<br/>generic Mountain/Cocoon/Renderer services"]
        AIRPROTO["Air.proto<br/>background services"]
        GROVEPROTO["Grove.proto<br/>WASM hosting extensions"]
    end

    VINEPROTO -->|"prost-build"| RUST["produced Rust types<br/>(tonic + prost)"]
    VINEPROTO -.->|"shared Wind Transport/Codec.ts"| TS["generic TS codec<br/>(node:http2 + fetch)"]
    GROVEPROTO --> RUST
    AIRPROTO --> RUST

    MOUNTAIN_SRV["Mountain<br/>gRPC Server<br/>port 50051"] -->|"serves"| VINEPROTO
    COCOON_CLI["Cocoon<br/>gRPC Client"] -->|"consumes"| TS
    AIR_SRV["Air<br/>gRPC Client"] -->|"consumes"| RUST
```

## Overview 📋

`Vine` defines the `gRPC` service contracts in `protobuf` (`.proto`) files:

- These are the source of truth for inter-component communication
- `Rust` code is produced via `prost`/`tonic-build` at compile time
- `TypeScript` uses the shared hand-written generic proto3 codec and gRPC
  framing module `Element/Wind/Source/Transport/Codec.ts`; there is no generated
  TypeScript proto tree

| Attribute       | Value                                                            |
| --------------- | ---------------------------------------------------------------- |
| Language        | `protobuf` (`.proto`)                                            |
| Rust impl       | `tonic` (server) + built `prost` types                           |
| TypeScript impl | shared Wind `Transport/Codec.ts` over `node:http2` / `fetch`     |
| Transport       | TCP loopback (`127.0.0.1` only)                                  |
| Security        | Session token auth + optional TLS (`Security` env configuration) |

---

## Architecture 🏗️

`Vine` is the protocol layer that enables all inter-component communication:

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
              |
              v
     +------------------+
```

### Protocol Files 📋

| File          | Location                                           | Defines                                                    |
| ------------- | -------------------------------------------------- | ---------------------------------------------------------- |
| `Vine.proto`  | `Element/Vine/Proto/Vine.proto`                    | Core `Mountain`<->`Cocoon` and renderer gRPC services      |
| `Water.proto` | `Element/Vine/Configuration/Generated/Water.proto` | Generated `ExtHostRPC` service/method entries (Water Emit) |
| `Air.proto`   | (in-source in `Air` Element)                       | `Mountain`<->`Air` background services                     |

---

## `protobuf` 📋

### `Vine.proto` 🌐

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

### `MountainService` (`Cocoon` -> `Mountain`) 🌐

| RPC                      | Direction              | Purpose                     |
| ------------------------ | ---------------------- | --------------------------- |
| `ProcessCocoonRequest`   | `Cocoon` -> `Mountain` | Generic request-response    |
| `SendCocoonNotification` | `Cocoon` -> `Mountain` | Fire-and-forget event       |
| `CancelOperation`        | `Cocoon` -> `Mountain` | Cancel an in-flight request |
| `OpenChannelFromCocoon`  | `Cocoon` -> `Mountain` | Multiplexed stream          |

### `CocoonService` (`Mountain` -> `Cocoon`) 🌐

| RPC                        | Direction              | Purpose                      |
| -------------------------- | ---------------------- | ---------------------------- |
| `ProcessMountainRequest`   | `Mountain` -> `Cocoon` | Generic request-response     |
| `SendMountainNotification` | `Mountain` -> `Cocoon` | Fire-and-forget notification |
| `CancelOperation`          | `Mountain` -> `Cocoon` | Cancel an in-flight request  |
| `OpenChannelFromMountain`  | `Mountain` -> `Cocoon` | Multiplexed stream           |

### `RendererService` (`Renderer` -> `Mountain`) 🌐

| RPC          | Direction                 | Purpose                                                        |
| ------------ | ------------------------- | -------------------------------------------------------------- |
| `Call`       | `Renderer` -> `Mountain`  | Generic request-response                                       |
| `Notify`     | `Renderer` -> `Mountain`  | Fire-and-forget notification                                   |
| `Cancel`     | `Renderer` -> `Mountain`  | Cancel an in-flight request by `RequestIdentifier`             |
| `OpenStream` | `Renderer` <-> `Mountain` | Bidirectional multiplexed `Envelope` channel                   |
| `Watch`      | `Mountain` -> `Renderer`  | Server-streaming event subscription; `Method` filters channels |

The typed per-method RPCs that earlier revisions listed were pruned:
`MountainService` and `CocoonService` expose four generic RPCs each, and
`RendererService` exposes five. `MainContext` methods travel through
`ProcessMountainRequest`/`OpenChannelFromMountain`; Wind's `GrpcChannelClient`
selects `RendererService` only for `Transport=VineGRPC|VineGRPCWeb`, while the
Tauri invoke transport stays the default.

`Air` speaks `Vine` via its own `AirService` (see `Element/Air/Proto/Air.proto`)
on port `50053`.

Streaming (`OpenChannelFromMountain` / `OpenChannelFromCocoon`) replaces the
older unary path for any caller that needs concurrent dispatch. Unary RPCs are
preserved for backward compatibility.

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

### `Spine` Service (`Cocoon` -> `Mountain`) 🌐

| RPC             | Direction              | Purpose                          |
| --------------- | ---------------------- | -------------------------------- |
| `PerformAction` | `Cocoon` -> `Mountain` | Execute an ActionEffect natively |
| `CancelAction`  | `Cocoon` -> `Mountain` | Cancel an in-flight action       |
| `StreamActions` | `Cocoon` -> `Mountain` | Open action streaming channel    |

---

## Message Types 📊

### Initialize 📦

```protobuf
message InitRequest {
    string workspace_path = 1;
    string app_root = 2;
    repeated ExtensionManifest extensions = 3;
    Configuration configuration = 4;
    map<string, string> environment = 5;
    string commit_hash = 6;
    ProductInfo product = 7;
}

message ProductInfo {
    string name = 1;
    string version = 2;
    string commit = 3;
    string quality = 4;
}
```

### Commands 💻

```protobuf
message CommandRequest {
    string command_id = 1;
    repeated bytes args = 2;       // Serialized arguments
    string caller_id = 3;
}

message CommandResponse {
    bytes result = 1;             // Serialized result
    bool success = 2;
    string error = 3;
}
```

### Language Features 🧩

```protobuf
message HoverRequest {
    string document_uri = 1;
    uint32 line = 2;
    uint32 column = 3;
}

message HoverResponse {
    string markup_content = 1;    // Markdown string
    uint32 range_start_line = 2;
    uint32 range_start_column = 3;
    uint32 range_end_line = 4;
    uint32 range_end_column = 5;
}
```

---

## Client Implementation 💻

`Cocoon`'s `gRPC` client is `Protocol/Relay.ts` and its server is
`Protocol/Server.ts`; both use `node:http2` and the shared generic codec
`@codeeditorland/wind/Target/Transport/Codec.js` (source:
`Element/Wind/Source/Transport/Codec.ts`). There is no `@grpc/grpc-js` client or
generated TypeScript proto tree:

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

Wind's renderer client `Service/GrpcChannelClient.ts` speaks
`Vine.RendererService` over the same codec (`NativeH2` for Node, `ConnectWeb`
for Browser/Tauri webviews).

---

## Server Implementation 💻

`Mountain`'s `gRPC` server
(`Element/Mountain/Configuration/Source/Vine/Server/`) uses `tonic` and mounts
`MountainService`, `CocoonService` and `RendererService` on the same
authenticated router (`Server/Initialize.rs`). `RendererService` dispatches
every generic request through the one
`Transport/RendererAdapter::dispatch_renderer_method` seam:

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

## Port Allocation ⚙️

| Service       | Port  | Transport    | Components                             |
| ------------- | ----- | ------------ | -------------------------------------- |
| Mountain Vine | 50051 | TCP loopback | `Mountain` (server), `Cocoon` (client) |
| Cocoon Vine   | 50052 | TCP loopback | `Cocoon` (server), `Mountain` (client) |
| Air Vine      | 50053 | TCP loopback | `Air` (server)                         |

Ports can be overridden via environment variables:

- `NetworkMountainPort` (default: 50051)
- `NetworkCocoonPort` (default: 50052)
- `NetworkAirPort` (default: 50053)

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
    PROTO["Proto/Vine.proto"] --> BS["Configuration/Build.rs via tonic-prost-build"]
    BS --> RS["Configuration/Source/Generated.rs<br/>Rust types and stubs"]
    PROTO -.-> TS["Wind/Source/Transport/Codec.ts<br/>shared generic TS codec"]
    TS --> COCOON["Cocoon Protocol/Relay.ts + Server.ts"]
    TS --> WIND["Wind Service/GrpcChannelClient.ts"]
    WATER["Configuration/Generated/Water.proto"] --> WBS["Configuration/Build.rs<br/>Water_Generated"]
    WBS --> WRS["OUT_DIR/vine.water.rs +<br/>vine.water.service.rs"]
```

### `Rust` (compile-time via `Configuration/Build.rs`) ⚙️

```rust
// Configuration/Build.rs (Vine)
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .out_dir(&OutDir)
        .compile_protos(&["Proto/Vine.proto"], &["Proto"])?;
    // Under Water_Generated: compile Configuration/Generated/Water.proto and
    // derive OUT_DIR/vine.water.service.rs dispatching to WaterService::Route.
    Ok(())
}
```

### `TypeScript` (shared generic codec) ⚙️

There is no TypeScript proto codegen step.
`Element/Wind/Source/Transport/Codec.ts` is the one hand-written proto3 codec
and gRPC framing module for the generic `Vine.proto` messages; it compiles to
`Element/Wind/Target/Transport/Codec.js` and is imported by Cocoon's
`Protocol/Relay.ts` and `Protocol/Server.ts` and by Wind's
`Service/GrpcChannelClient.ts`. The generated
`Configuration/Generated/Water.proto` carries 172 shape-level `ExtHostRPC` RPCs
(per-method `<Shape>__<method>` RPCs are pruned).

---

## Shim Compatibility 🔌

| Low-Level Shim                                 | Coverage Shim                      |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the `Land` deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level
> (orange) and the application service level (blue). Gated behind `TierShim` env
> var (default: `None` - zero overhead). See the
> [Shim documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Shim.md).

**Shim Modules:** No shim-specific modules - events routed through
`Wind`/`Mountain`/`Cocoon`.

---

## Related Documentation 📖

- [Mountain](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) -
  `gRPC` server implementation
- [Cocoon](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md) -
  `gRPC` client implementation
- [Air](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md) -
  Background daemon (`gRPC` consumer)
- [Grove](https://github.com/CodeEditorLand/Grove/tree/Current/Documentation/GitHub/Architecture.md) -
  WASM host (`gRPC` consumer)
- [InterComponentProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/InterComponentProtocol.md) -
  Full protocol specification

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Vine) |
[Report an Issue](https://github.com/CodeEditorLand/Vine/issues)
