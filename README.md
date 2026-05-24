# C5ISR Claw Rust

C5ISR Claw Rust is a Rust implementation of an autonomous C5ISR reconnaissance-strike-BDA simulation loop. It mirrors the Python version's six-stage workflow while using Rust-native state models, async HTTP calls to an Anthropic-compatible API, synthetic battlefield simulation, and terminal output.

This project is a simulation and workflow prototype. It models decision flow, tool calls, synthetic intelligence, simulated strike execution, and battle damage assessment; it is not an operational command-and-control system.

## Scenario

The included scenarios model campaign-level loops such as:

- `air_interdiction.json`: interdict supply depots, armor columns, and command nodes.
- `coastal_defense.json`: suppress coastal defense assets and neutralize an integrated air-defense network.

Each scenario defines area, mission objectives, enemy force groups, friendly weapon platforms, munitions, and maximum cycles.

## Architecture

```mermaid
flowchart TD
    A[Scenario JSON] --> B[Battlefield]
    A --> C[C5ISRState]
    B --> D[IntelGenerator]

    subgraph Agents[Six Agent Nodes]
        N1[Intelligence Collection]
        N2[Situation Analysis]
        N3[Target Identification]
        N4[Strike Planning]
        N5[Execution Control]
        N6[Battle Damage Assessment]
    end

    subgraph Tools[Tool Modules]
        T1[sensor]
        T2[analysis]
        T3[targeting]
        T4[planning]
        T5[execution]
        T6[bda]
    end

    subgraph External[External Model API]
        API[Anthropic-compatible Messages API]
    end

    D --> T1
    C --> N1
    N1 --> N2 --> N3 --> N4 --> N5 --> N6
    N6 --> Q{mission complete<br/>or max cycles?}
    Q -->|continue| N1
    Q -->|end| SUM[Mission Summary]

    N1 <--> API
    N2 <--> API
    N3 <--> API
    N4 <--> API
    N5 <--> API
    N6 <--> API

    N1 <--> T1
    N2 <--> T2
    N3 <--> T3
    N4 <--> T4
    N5 <--> T5
    N6 <--> T6

    T5 --> B
    T6 --> B
    B --> C
    C --> UI[Dashboard / Plain Logs]
```

## Runtime Flow

```mermaid
sequenceDiagram
    participant Main
    participant Runner as graph run_loop
    participant Agent
    participant API as Model API
    participant Tools
    participant BF as Battlefield
    participant UI

    Main->>BF: load scenario and create simulation
    Main->>Runner: initialize C5ISRState
    loop each cycle
        Runner->>Agent: run intelligence node
        Agent->>API: request tool-guided reasoning
        Agent->>Tools: collect synthetic intel
        Runner->>Agent: run situation node
        Runner->>Agent: run targeting node
        Runner->>Agent: run strike planning node
        Runner->>Agent: run execution node
        Tools->>BF: execute simulated strike
        Runner->>Agent: run BDA node
        Tools->>BF: generate post-strike assessment
        Runner->>UI: print dashboard/log update
    end
```

## Module Map

- `src/main.rs`: CLI entrypoint, scenario loading, model client setup, loop startup.
- `src/graph.rs`: six-node loop runner and cycle termination logic.
- `src/state.rs`: shared `C5ISRState` and threat-level state.
- `src/agents/`: node implementations and Anthropic-compatible ReAct/tool loop client.
- `src/tools/`: sensor, analysis, targeting, planning, execution, and BDA tool modules.
- `src/simulation/`: battlefield model, scenario loader, and synthetic intelligence generation.
- `src/models/`: target, weapon, order, and BDA types.
- `src/ui/`: dashboard and mission summary output.
- `scenarios/`: sample mission definitions.

## Requirements

- Rust toolchain with Cargo
- `ANTHROPIC_API_KEY` in the environment

Optional environment variables:

```bash
ANTHROPIC_BASE_URL=https://api.jiekou.ai/anthropic
ANTHROPIC_MODEL=claude-opus-4-6
```

## Running

Run the default scenario:

```bash
cargo run
```

Run without the dashboard:

```bash
cargo run -- --no-dashboard
```

Run a specific scenario:

```bash
cargo run -- --scenario scenarios/coastal_defense.json --no-dashboard
```

Set cycle count and random seed:

```bash
cargo run -- --max-cycles 3 --seed 123 --no-dashboard
```

Build release binary:

```bash
cargo build --release
```

## Notes

- The simulation uses generated battlefield entities and probabilistic strike outcomes.
- Tool modules bridge agent requests to the in-memory simulation.
- Execution and BDA mutate or inspect battlefield state.
- Dashboard output is terminal-based; `--no-dashboard` prints plain node updates.
