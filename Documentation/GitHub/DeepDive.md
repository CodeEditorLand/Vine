# Vine - Deep Dive

Vine provides the technical foundation gRPC protocol layer within the Land
ecosystem. **Vine** defines the strongly-typed inter-process communication
contracts used between Mountain and Cocoon, with Air as an additional gRPC
consumer.

---

## Architecture

Vine is a contract-first protocol layer. The `.proto` file is the source of
truth; generated Rust code via `prost-build`/`tonic` is shared by Mountain, Air,
and Cocoon.

```mermaid
graph TB
    subgraph "Vine - Protocol Layer"
        VineProto["Vine.proto\nMountain ↔ Cocoon\n(Vine Pro colocated)"]
        MessageTypes["Message/\nShared message definitions"]
        ServiceDefs["Service/\ngRPC service interfaces"]
        ClientStubs["Client/\nGenerated client code"]
    end

    subgraph "Mountain - gRPC Server Host"
        VineServer["Vine gRPC Server\ntonic implementation:50051"]
    end

    subgraph "Clients"
        CocoonClient["Cocoon gRPC Client\nNode.js service connector"]
        AirClient["Air gRPC Client\nbackground daemon consumer"]
    end

    VineProto --> VineServer
    VineProto --> CocoonClient
    VineProto --> AirClient
```

---

## Key Modules

| Path                                   | Description                                                                                                                                                                                                |
| :------------------------------------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Proto/Vine.proto`                     | Hand-authored gRPC schema (`MountainService` + `CocoonService`)                                                                                                                                            |
| `Configuration/Generated/`             | Water Emit contract: `Water.proto` (`ExtHostRPC` rpcs), `RPC.rs` (`ExtHostRPC/*` handler rows), `Module.rs`, `.Water_Emit.json`                                                                            |
| `Configuration/Source/Library.rs`      | Crate root: port constants, protocol version, constants                                                                                                                                                    |
| `Configuration/Source/Host.rs`         | `VineHost` + `IPCProvider` embedder seam                                                                                                                                                                   |
| `Configuration/Source/Generated.rs`    | prost-built types + tonic clients/servers from `Proto/Vine.proto`                                                                                                                                          |
| `Configuration/Source/WaterService.rs` | `WaterService::Route`/`Outcome` + generated `ExtHostRpc` trait dispatch into `RPC.rs` rows                                                                                                                 |
| `Configuration/Source/Boundary.rs`     | Product-plane boundary gate (`Report`, `Check`): generated tree == manifest, `RouteState` ProductTile consumption, proto↔rows parity                                                                       |
| `Configuration/Source/Route.rs`        | Route-aware transport/security policy: `LandRoute*` record → `Policy` (`Transport` Disabled/Loopback/Bridge/Remote, `TLS` Optional/Required, token, loopback); `ROUTES` maps R1-R43 and every profile name |
| `Configuration/Source/Client/`         | Connection helpers, request/notification dispatch, sidecar health checks                                                                                                                                   |
| `Configuration/Source/Server/`         | Bind helpers (route bind policy, `MaxConnections` ceiling, `ConnectionTimeout` admission timeout) + notification handler tree                                                                              |
| `Configuration/Source/Multiplexer.rs`  | Bidirectional streaming envelope multiplexer (`LAND_VINE_STREAMING=1`)                                                                                                                                     |
| `Configuration/Source/Error.rs`        | Canonical `VineError` variants                                                                                                                                                                             |
| `Configuration/Source/Policy.rs`       | One home for ports, addresses, timeouts and ceilings                                                                                                                                                       |

The protocol implementation spans Mountain's `Source/RPC/Vine/` (server), Air's
Vine client modules, and Cocoon's `Source/Effect/RPCServer.ts` (client). The
Vine Element owns the schema and shared Rust types; the `ExtHostRPC/*` handler
rows and `Water.proto` are generated by Water Emit from the resolved
`RouteState` ProductTile rows and consumed by `WaterService`.

---

## Data Flow

The following diagram shows how a VS Code command travels from Sky/Wind through
the Vine protocol to Cocoon and back.

```mermaid
sequenceDiagram
    participant Wind as Wind Service Layer
    participant Mountain as Mountain gRPC Server
    participant Vine as Vine Protocol
    participant Cocoon as Cocoon Extension Host

    Wind->>Mountain: Tauri invoke (executeCommand)
    Mountain->>Vine: Serialize to CommandRequest protobuf
    Vine->>Cocoon: gRPC unary call
    Cocoon->>Vine: CommandResponse protobuf
    Vine->>Mountain: Deserialize response
    Mountain->>Wind: Tauri event with result
```

**Communication patterns supported by Vine:**

- **Unary RPC** - Request/response for commands and queries.
- **Server streaming** - Mountain streams events (terminal output, diagnostics)
  to Cocoon.
- **Client streaming** - Cocoon sends batched registration calls at startup.
- **Bidirectional streaming** - Used by the Spine protocol for real-time
  extension host coordination.

---

## Integration Points

| Connecting Element | Direction       | Mechanism                  | Description                                                        |
| :----------------- | :-------------- | :------------------------- | :----------------------------------------------------------------- |
| **Mountain**       | Server          | tonic gRPC server          | Hosts Vine server on `50051`; handles incoming RPC from Cocoon/Air |
| **Cocoon**         | Client          | Node.js `grpc-js` / Bridge | Connects to Mountain's Vine server                                 |
| **Air**            | Server + Client | tonic gRPC                 | Hosts AirService on `50053`; also connects back to Mountain        |

**Listening addresses:**

| Service       | Address       |
| :------------ | :------------ |
| Mountain Vine | `[::1]:50051` |
| Cocoon Vine   | `[::1]:50052` |
| Air Vine      | `[::1]:50053` |

---

## Configuration

| Parameter | Value              | Description                                                                                                                                                                                                                                                             |
| :-------- | :----------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Transport | TCP loopback       | `[::1]` only; no external exposure                                                                                                                                                                                                                                      |
| Security  | Session token auth | Optional TLS (`Security` env configuration); token required for transport; route policy (`Route.rs`) selects Disabled/Loopback/Bridge/Remote, requiring TLS and allowing non-loopback only on Remote routes                                                             |
| Limits    | `Policy` ceilings  | `SpawnBindTask::Bind::Fn` enforces `MaxConnections` (100) and `ConnectionTimeout` (30 s) through `Server::ConnectionLimit::Limit::Fn`; the multiplexer enforces the sink/pending/reverse-task ceilings; `ConnectToSideCar` bounds each attempt by the remaining `ConnectBudget` |

Addresses are listed in [Integration Points](#integration-points).

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
