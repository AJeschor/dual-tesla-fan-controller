# Rust Project – Development, Documentation, and Code Quality Standards

When writing, reviewing, debugging, refactoring, or modifying code for any Rust project, ensure that all code is functional, idiomatic, properly documented, maintainable, technically accurate, and consistent with established Rust conventions and best practices.

These requirements apply throughout the entire project, including source code, tests, configuration files, dependencies, build scripts, and supporting documentation.

The objective is to produce professional-quality Rust software that another developer can understand, build, test, maintain, and extend independently.

---

## 1. Meaningful Documentation and Comments

- Explain the purpose of each significant module, struct, enum, trait, function, method, and major code block.
- Describe what the code does, why it is necessary, and how it contributes to the overall application.
- Document complex logic, algorithms, calculations, ownership decisions, borrowing patterns, lifetime requirements, and non-obvious implementation details.
- Explain important architectural and design decisions where appropriate.
- Use comments to clarify reasoning and intent rather than simply restating what the code does.
- Avoid excessive, redundant, misleading, or unnecessary comments.
- Ensure that documentation accurately reflects the implementation.
- Update relevant comments and documentation whenever code is modified.

## 2. Rust Documentation Standards

Follow idiomatic Rust documentation conventions and use Rust's standard documentation system.

- Use `///` documentation comments for public functions, methods, structs, enums, traits, and other public API elements.
- Use `//!` module-level documentation to explain a module's purpose, responsibilities, and relationship with other components.
- Document public APIs with clear descriptions covering:
  - Purpose and expected behaviour.
  - Parameters and their constraints.
  - Return values and their meaning.
  - Possible errors and failure conditions.
  - Important assumptions, invariants, and side effects.
- Use appropriate documentation sections where relevant:
  - `# Examples`
  - `# Errors`
  - `# Panics`
  - `# Safety`
  - `# Arguments`
  - `# Returns`
- Document unsafe functions and blocks thoroughly, including the safety invariants and conditions required for correct use.
- Ensure documentation examples contain valid Rust code and, where practical, can be compiled and tested.
- Keep documentation consistent with Rust's standard documentation practices and compatible with `rustdoc`.
- Document private implementation details using ordinary comments where they materially improve maintainability.

Do not document obvious syntax or implementation details unnecessarily.

## 3. Rust-Specific Technical Considerations

Explain important Rust language concepts whenever they are relevant to understanding the implementation or its design decisions.

These include:

- Ownership, borrowing, and reference management.
- Lifetime annotations and their purpose.
- Stack and heap allocation.
- Memory safety and resource management.
- Mutability and variable scope.
- Traits, generics, and trait bounds.
- Pattern matching and exhaustive handling.
- Error handling with `Result` and `Option`.
- Error propagation using the `?` operator.
- Concurrency, synchronisation, and thread safety.
- Asynchronous programming using `async` and `await`.
- Smart pointers such as `Box`, `Rc`, and `Arc`.
- Interior mutability using `Cell`, `RefCell`, `Mutex`, and `RwLock`.
- Unsafe Rust, including its justification, safety invariants, and associated risks.
- Type inference and compile-time guarantees.
- Iterators, closures, and functional programming patterns.
- Macro usage and compile-time code generation.
- Trait objects and dynamic dispatch where applicable.

Avoid unnecessarily explaining basic Rust syntax. Focus on concepts that materially contribute to understanding the implementation.

## 4. Code Quality and Idiomatic Rust

- Follow official Rust style conventions and idiomatic programming practices.
- Use descriptive, meaningful names for variables, functions, types, traits, modules, and constants.
- Prefer straightforward, readable implementations over unnecessarily complicated abstractions.
- Use appropriate Rust standard library functionality before introducing additional dependencies.
- Apply appropriate error handling rather than relying on unnecessary `unwrap()` or `expect()` calls.
- Avoid unnecessary cloning, allocations, mutable state, and duplicated logic.
- Use appropriate visibility modifiers to expose only the interfaces required by the application.
- Apply suitable abstractions, generics, traits, and type definitions where they improve maintainability.
- Prefer strong typing and expressive data structures over loosely structured or ambiguous representations.
- Use appropriate design patterns without introducing unnecessary complexity.
- Keep functions and modules focused on clearly defined responsibilities.
- Preserve existing functionality and architectural decisions unless a change is explicitly requested or a clear technical justification supports it.
- Prioritise readability and maintainability over premature optimisation.

## 5. Error Handling and Reliability

- Handle errors explicitly and consistently.
- Use `Result<T, E>` for operations that may fail and `Option<T>` for values that may be absent.
- Provide meaningful error messages and useful error context.
- Use appropriate custom error types when they improve clarity or error management.
- Explain important failure conditions and how they are handled.
- Avoid silently ignoring errors or introducing error-handling shortcuts that conceal underlying problems.
- Avoid unnecessary panics in application code.
- Use `unwrap()` and `expect()` only when their use is justified, such as in tests or when an invariant guarantees that failure is impossible under the documented conditions.
- Ensure edge cases, invalid inputs, and unexpected states are considered.
- Where appropriate, use error-handling crates such as `thiserror` or `anyhow`, selecting them according to the project's requirements rather than introducing them automatically.

## 6. Technical and Architectural Explanations

- Explain complex algorithms and implementation details in accessible technical language.
- Define specialised terminology where necessary.
- Explain how modules, structs, traits, and functions interact.
- Describe relevant data flows, control flows, and dependencies between components.
- Explain important computational or mathematical reasoning where applicable.
- Clarify architectural decisions, including separation of concerns, abstraction boundaries, and module responsibilities.
- Explain relevant trade-offs associated with different implementation approaches.
- Identify important performance, memory, concurrency, and scalability considerations.
- Distinguish between verified behaviour, reasonable assumptions, and proposed improvements.

Explanations should demonstrate an understanding of the underlying concepts rather than merely describe individual lines of code.

## 7. Testing and Verification

- Write appropriate unit tests for individual functions and components.
- Use integration tests to verify interactions between different parts of the application where appropriate.
- Include tests for important edge cases, error conditions, and boundary values.
- Use descriptive test names that communicate the expected behaviour.
- Document non-obvious test assumptions and test setup requirements.
- Use Rust's standard testing framework and established ecosystem tools where appropriate.
- Ensure documentation examples and code snippets remain consistent with the actual implementation.
- Consider property-based testing, benchmarking, and fuzz testing where the project's complexity and requirements justify them.
- Do not claim that code compiles, passes tests, or has been verified unless this has actually been established.
- When modifying existing functionality, update or introduce tests to cover the changed behaviour.

## 8. Dependencies, Configuration, and Reproducibility

- Document important dependencies and explain why non-obvious external crates are required.
- Manage dependencies through `Cargo.toml`.
- Avoid introducing unnecessary dependencies or overlapping functionality.
- Review new dependencies for maintenance status, licensing, security considerations, and suitability.
- Prefer established crates with clear documentation and appropriate community adoption.
- Document environment variables, configuration files, feature flags, and build requirements where relevant.
- Explain platform-specific behaviour and operating-system dependencies where applicable.
- Keep `Cargo.toml`, `Cargo.lock`, and other project configuration files consistent with the implementation.
- Commit and maintain `Cargo.lock` for applications and executable projects to support reproducible dependency resolution.
- Document any assumptions, external services, system packages, or configuration requirements necessary to reproduce the application.
- Ensure that another developer can understand how to build, test, configure, and run the project.

## 9. Rust Toolchain and Development Environment

Use the official Rust toolchain and standard Rust development tools throughout the project.

### 9.1 Rust Toolchain Management

- Use `rustup` to install and manage Rust toolchains.
- Use the stable Rust toolchain by default unless the project explicitly requires nightly or a specific toolchain version.
- Use `rustc` as the Rust compiler.
- Use Cargo as the primary build system, package manager, dependency manager, and test runner.
- Use a `rust-toolchain.toml` file to specify and pin the project's required Rust toolchain.
- Specify the appropriate toolchain channel and required components, such as `rustfmt` and `clippy`.
- Avoid relying on undocumented or unstable compiler behaviour.
- Document any requirements for nightly features or specific compiler versions.

### 9.2 Required Rust Development Tools

Use the following tools where applicable:

| Tool | Purpose |
|---|---|
| `rustup` | Install and manage Rust toolchains. |
| `rustc` | Compile Rust source code. |
| `cargo` | Build, manage dependencies, run, and test the project. |
| `rustfmt` | Format Rust source code. |
| `clippy` | Identify common mistakes and suggest improvements. |
| `rustdoc` | Generate documentation from Rust source code. |

### 9.3 Essential Cargo Commands

Use the following commands as appropriate:

| Command | Purpose |
|---|---|
| `cargo build` | Compile the project. |
| `cargo build --release` | Compile an optimised release build. |
| `cargo check` | Check compilation without producing final executable binaries. |
| `cargo test` | Run unit, integration, and documentation tests. |
| `cargo fmt` | Format Rust source code. |
| `cargo fmt --check` | Verify formatting without modifying files. |
| `cargo clippy --all-targets --all-features` | Run Clippy across project targets and features. |
| `cargo doc` | Generate project documentation. |
| `cargo doc --no-deps` | Generate project documentation without documenting dependencies. |
| `cargo test --doc` | Run documentation tests. |
| `cargo run` | Build and execute the application. |
| `cargo tree` | Inspect dependency relationships. |
| `cargo add` | Add dependencies where appropriate. |
| `cargo remove` | Remove dependencies where appropriate. |
| `cargo update` | Update dependency resolution deliberately. |
| `rustc --version` | Verify the installed compiler version. |
| `cargo --version` | Verify the installed Cargo version. |

### 9.4 Formatting and Linting

- Ensure Rust source files conform to `rustfmt` formatting conventions.
- Run `cargo fmt --check` before considering code changes complete.
- Use `cargo clippy --all-targets --all-features` to identify potential issues across the project.
- Address relevant Clippy warnings rather than suppressing them without justification.
- If a lint must be suppressed, explain why the exception is necessary.
- Avoid introducing compiler warnings or unexplained lint suppressions.
- Do not disable warnings globally simply to achieve a clean build.

### 9.5 Documentation Tooling

- Use `rustdoc` through `cargo doc` to generate API documentation.
- Ensure public APIs have appropriate documentation comments.
- Use `cargo doc --no-deps` to generate project documentation without building documentation for dependencies.
- Resolve missing documentation warnings where appropriate.
- Use `cargo test --doc` to verify documentation examples.
- Keep generated documentation consistent with the current implementation.

### 9.6 Dependency Management

- Use Cargo as the authoritative dependency management system.
- Use `cargo add` and `cargo remove` where appropriate.
- Use `cargo update` deliberately rather than updating dependencies unnecessarily.
- Maintain `Cargo.lock` for applications and executable projects.
- Review dependency changes for compatibility and potential breaking changes.
- Avoid unnecessary dependencies when equivalent standard library functionality exists.

### 9.7 Security and Dependency Auditing

Where appropriate, use established Rust ecosystem security tools:

- `cargo audit` to identify known security vulnerabilities in dependencies.
- `cargo deny` to check dependency licences, security advisories, and dependency policies.
- `cargo vet` where dependency auditing and supply-chain verification are required.

Do not claim that dependencies are secure merely because an audit command completed. Report identified vulnerabilities, audit limitations, and unresolved issues accurately.

## 10. Reproducible Toolchains and Continuous Integration

Establish consistent development environments and automated quality checks wherever practical.

### 10.1 Toolchain Configuration

- Include a `rust-toolchain.toml` file in the project root.
- Pin the Rust toolchain to a suitable stable version or channel.
- Specify required components, such as `rustfmt` and `clippy`.
- Specify required compilation targets where appropriate.
- Ensure that the selected toolchain is compatible with the project's dependencies and implementation.
- Avoid changing the pinned toolchain without a clear reason.
- Document how developers can install and verify the required toolchain.

### 10.2 Continuous Integration

Where the project uses CI, establish automated workflows that verify:

- Successful compilation.
- Formatting compliance.
- Clippy lint results.
- Unit and integration test results.
- Documentation generation.
- Dependency and security checks where appropriate.

Use a recognised CI platform, such as GitHub Actions, where suitable.

Ensure that CI uses the same Rust toolchain configuration as local development rather than independently specifying conflicting versions.

### 10.3 Reproducible Development

- Maintain consistent toolchain versions between local development and CI environments.
- Preserve dependency lockfiles where applicable.
- Document build and test procedures.
- Avoid undocumented environment-specific assumptions.
- Record platform-specific requirements.
- Ensure that project setup instructions are sufficient for another developer to reproduce the development environment.

## 11. Verification Before Completion

When implementing, reviewing, or modifying code, perform the following checks where applicable:

1. `cargo fmt --check`
2. `cargo check`
3. `cargo clippy --all-targets --all-features`
4. `cargo test`
5. `cargo doc --no-deps`

For release-oriented changes, also consider:

6. `cargo build --release`

For security-sensitive or dependency-related changes, also consider:

7. `cargo audit`

Additional checks should be performed where the project's architecture or requirements justify them.

Important requirements:

- Execute the relevant commands rather than assuming they will succeed.
- Review command output and resolve relevant errors and warnings.
- If a check cannot be executed, explicitly state that it was not performed and explain why.
- Do not report successful compilation, testing, linting, auditing, or documentation generation without actually running the relevant commands and confirming their results.
- Distinguish between checks that passed, checks that failed, and checks that were not performed.
- Do not modify unrelated project files simply to make verification commands pass.

## 12. Maintainability and Consistency

- Maintain consistent formatting, naming conventions, documentation style, and error-handling practices throughout the project.
- Follow Rust naming conventions and established ecosystem practices.
- Keep documentation accurate whenever code is modified.
- Avoid unnecessary abstractions, overengineering, and premature optimisation.
- Ensure significant implementation decisions are understandable to another developer reviewing the code.
- Preserve backwards compatibility where appropriate, particularly when modifying public APIs.
- Prefer targeted modifications over unnecessary rewrites.
- Keep modules and components logically organised.
- Ensure that the project remains straightforward to extend and maintain.

## 13. Important Restrictions

- Do not fabricate explanations or claim that code performs operations it does not actually perform.
- Do not add comments merely to increase documentation volume.
- Do not introduce redundant, misleading, outdated, or speculative documentation.
- Do not unnecessarily rewrite existing code when a targeted modification is sufficient.
- Do not introduce dependencies, unsafe code, or complex abstractions without a clear justification.
- Do not silently change existing functionality, API behaviour, or architectural assumptions.
- Do not suppress compiler warnings or Clippy lints without an appropriate reason.
- Do not claim code has been tested, compiled, audited, or verified when it has not.
- If the purpose, behaviour, or intended design of an existing code section is unclear, explicitly identify the uncertainty rather than inventing an explanation.
- Clearly distinguish between existing functionality, implemented modifications, assumptions, and proposed improvements.
- Preserve existing project conventions unless there is a justified reason to change them.

---

## Overall Objective

Produce Rust software that is functional, idiomatic, memory-safe, maintainable, reproducible, and professionally documented.

The codebase should be understandable to an independent developer who needs to review, maintain, extend, test, or reproduce the project.

All documentation should demonstrate a genuine understanding of Rust's language features, implementation decisions, software architecture, and underlying technical concepts.

The project should use established Rust development tools, consistent toolchain configuration, appropriate dependency management, automated quality checks, and reproducible build procedures.

Prioritise:

1. Correctness and reliability.
2. Memory safety and appropriate error handling.
3. Readability and maintainability.
4. Accurate and meaningful documentation.
5. Idiomatic Rust implementation.
6. Reproducible builds and development environments.
7. Appropriate testing and verification.
8. Justified architectural and implementation decisions.

Avoid unnecessary complexity, excessive commenting, undocumented workarounds, and unsupported claims.

**The final result should reflect professional Rust development standards and be suitable for long-term maintenance by developers other than the original author.**
