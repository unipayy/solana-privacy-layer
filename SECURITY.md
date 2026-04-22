# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take security vulnerabilities seriously. Please follow responsible disclosure practices.

### How to Report

DO NOT create public GitHub issues for security vulnerabilities.

Report via:
- GitHub Security Advisory (private vulnerability reporting)
- Create a private security advisory at: [github.com/unipayy/solana-privacy-layer/security/advisories](https://github.com/unipayy/solana-privacy-layer/security/advisories)

### What to Include

- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if available)

### Response Timeline

- Initial Response: Within 48 hours
- Status Update: Within 7 days
- Fix Timeline:
  - Critical: 1-7 days
  - High: 7-30 days
  - Medium: 30-90 days

## Security Best Practices

### For Users

- Never commit private keys or seed phrases
- Use environment variables for sensitive configuration
- Validate all input addresses
- Enable rate limiting in production
- Use HTTPS endpoints only

### Cryptographic Security

- Ephemeral keypairs generated with OS-level CSPRNG
- Ed25519 signatures for all transactions
- SHA-256 for address derivation
- No private keys stored on disk

### Privacy Model Disclosure

The privacy layer implements a graph-break primitive:

- Against passive chain analysis: source and destination addresses are not directly linkable
- Against active adversary with routing layer access: linkability is recoverable through server logs

This is not a zero-knowledge mixer. Users are informed of this tradeoff before each private transfer.

## Known Security Considerations

### Transaction Routing

- Multi-hop routing introduces latency (15-30s per transfer)
- Each hop is a separate on-chain transaction
- Routing layer has visibility into source/destination mapping

### MEV Protection

- Jito bundle integration provides frontrunning protection
- Tips are required for bundle inclusion
- No guarantee of execution order

### Risk Assessment

- Honeypot detection is heuristic-based
- Sanctions list checks are point-in-time
- Liquidity scores may change rapidly

## Compliance

- OFAC sanctions screening
- No custody of user funds
- Stateless service architecture
- No KYC required

## Contact

Security concerns: [GitHub Security Advisories](https://github.com/unipayy/solana-privacy-layer/security/advisories)
General questions: [GitHub Discussions](https://github.com/unipayy/solana-privacy-layer/discussions)
