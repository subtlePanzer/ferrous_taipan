# An implementation of the `Taipan` programming language written in Rust ###

## Primary Author: Riley Lorenz

## Proudly free of GenAI

### Changes from the C/C++ version of `Taipan`:
* Removed VEXOS-specific features and integrations
* Better internal bounds handling preventing hypothetical edge-case errors
* Better memory safety
* Support for embedding/calling from external code
* Eliminated static VM design, allowing parallel instances to execute simultaneously
* (Planned) Register based bytecode
* (Planned) Reimplement the deprecated ternary conditional (?:)
* (Planned) Bitwise operations
* (Planned) Add OOP support
* (Planned) Intermediate representation or optimising compiler

### TODO:
- [X] Setup basic structure and implement basic VM
- [ ] Implement compiler
- [ ] Implement cross-compilation to IR
- [ ] Compiler optimisations
- [ ] VM interrupts
- [ ] Garbage collection
- [ ] Full instruction-set from legacy `Taipan`
- [ ] Full compliance with legacy `Taipan`
- [ ] Write standard library
- [ ] Integrate more data structures
- [ ] Add OOP support (Classes + Inheritance)

- [X] >80% code coverage

---
Taipan and Ferrous Taipan, along with related materials including source code, scripts, documents, etc are (c) Riley Lorenz 2027
