# Development Roadmap

## Phase: Repository Setup (Done)
✅ Project directory created
✅ Initial README with spec
✅ GitHub repository created

## Phase: Core Version Resolution
1. **Project Template (v0.1.0)**
   - [ ] Create `Sola.yaml` template and spec
   - [ ] Implement basic version file parser
   - [ ] Write unit tests for version parsing

2. **Version Switcher (v0.2.0)**
   - [ ] Detect installed versions
   - [ ] Download missing versions via `agave-install`
   - [ ] Implement `sola switch` command
   - [ ] Add `solana --version` verification

3. **Environment Management (v0.3.0)**
   - [ ] Isolate environment variables
   - [ ] Implement `sola init` command
   - [ ] Add `sola doctor` validation tools

4. **Error Handling (v0.4.0)**
   - [ ] Version conflict detection
   - [ ] Dependency compatibility matrix
   - [ ] Fallback version resolution

## Phase: Advanced Features (Future)
- Anchor version management
- Rust toolchain pinning
- Interactive version selector
- VS Code extension integration

## Quality Gates
- 100% unit test coverage on parser
- Integration tests against official Solana versions
- CI pipeline for all platforms (Linux/macOS)

## Open Questions
1. How should we handle deprecated versions?
2. What UX for missing dependencies?
3. Should we integrate with Cargo workspaces?