# Contributing to Solana Privacy Layer

Thank you for considering contributing to this project.

## Development Process

### 1. Fork and Clone

```bash
git clone https://github.com/unipayy/solana-privacy-layer.git
cd solana-privacy-layer
```

### 2. Setup Development Environment

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install dependencies
cargo build

# Run tests
cargo test
```

### 3. Create a Branch

```bash
git checkout -b feature/your-feature-name
```

Branch naming conventions:
- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `perf/` - Performance improvements
- `test/` - Test additions

### 4. Make Changes

- Write clean, idiomatic Rust code
- Follow existing code style
- Add tests for new features
- Update documentation as needed

### 5. Commit Guidelines

Follow conventional commits:

```
type(scope): subject

body

footer
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `perf`: Performance improvement
- `test`: Test additions
- `refactor`: Code refactoring
- `chore`: Maintenance

Examples:

```bash
git commit -m "feat(routing): add multi-hop privacy routing"
git commit -m "fix(crypto): handle edge case in address derivation"
git commit -m "docs(readme): update installation instructions"
```

### 6. Testing

```bash
cargo test                    # Run all tests
cargo test --lib             # Unit tests only
cargo test --test '*'        # Integration tests
cargo bench                  # Run benchmarks
```

### 7. Code Quality

```bash
cargo fmt                    # Format code
cargo clippy                 # Lint code
cargo check                  # Type check
```

## Pull Request Guidelines

### PR Title Format

```
type(scope): description
```

### PR Description

- Description of changes
- Type of change (bug fix, feature, breaking change)
- Testing performed
- Related issues

## Code Style

### Rust

- Use `rustfmt` for formatting
- Follow Rust API guidelines
- Prefer explicit types over inference in public APIs
- Document public APIs with rustdoc comments

```rust
/// Generate ephemeral keypair for privacy routing
///
/// # Returns
///
/// A new Ed25519 keypair generated with OS-level CSPRNG
///
/// # Errors
///
/// Returns `PrivacyError::CryptoError` if keypair generation fails
pub fn generate_ephemeral_keypair() -> Result<Keypair> {
    // Implementation
}
```

### TypeScript

- Use TypeScript strict mode
- Prefer `async/await` over promises
- Document public APIs with JSDoc

```typescript
/**
 * Execute private transfer through routing layer
 *
 * @param params - Transfer parameters
 * @returns Transfer result with signature and status
 */
async executePrivateTransfer(params: PrivateTransferParams): Promise<TransferResult> {
  // Implementation
}
```

## Testing Guidelines

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_derivation() {
        let seed = b"test_seed";
        let addr = derive_address(seed, 0).unwrap();
        assert_eq!(addr.to_bytes().len(), 32);
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_private_transfer() {
    let config = PrivacyConfig::default();
    let layer = PrivacyLayer::new(config).unwrap();
    // Test implementation
}
```

## Documentation

- Update README.md for user-facing changes
- Update architecture.md for design changes
- Add examples for new features
- Keep CHANGELOG.md updated

## Questions?

- Check existing issues
- Create a new issue for bugs
- Start a discussion for questions

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
