# Deployment Guide

## Production Deployment

### Prerequisites

- Rust 1.75 or higher
- Solana CLI tools
- RPC endpoint (Helius, QuickNode, or self-hosted)
- Server with 2GB+ RAM

### Building for Production

```bash
cargo build --release
```

Binary location: `target/release/privacy-router`

### Configuration

Set environment variables:

```bash
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
export ROUTING_FEE_BPS=10
export MAX_HOPS=3
export TIMEOUT_SECONDS=30
```

### Running the Service

```bash
./target/release/privacy-router
```

### Docker Deployment

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates
COPY --from=builder /app/target/release/privacy-router /usr/local/bin/
CMD ["privacy-router"]
```

Build and run:

```bash
docker build -t solana-privacy-layer .
docker run -e SOLANA_RPC_URL=https://api.mainnet-beta.solana.com solana-privacy-layer
```

### Monitoring

Monitor service health:

```bash
# Check logs
journalctl -u privacy-router -f

# Monitor metrics
curl http://localhost:9090/metrics
```

### Security Considerations

1. Use dedicated RPC endpoint with rate limiting
2. Enable firewall rules
3. Rotate ephemeral keypairs regularly
4. Monitor for suspicious activity
5. Keep dependencies updated

### Scaling

For high-throughput deployments:

- Use load balancer (nginx, HAProxy)
- Deploy multiple instances
- Use Redis for distributed caching
- Implement request queuing

### Backup and Recovery

No persistent state to backup. Service is stateless.

### Troubleshooting

Common issues:

1. RPC rate limiting: Use dedicated endpoint
2. Transaction failures: Check network congestion
3. Memory issues: Increase server resources

## Client Deployment

### NPM Package

Publish to npm:

```bash
cd client
npm run build
npm publish
```

### CDN Deployment

For browser usage:

```html
<script src="https://unpkg.com/@solana-privacy/client@0.2.0/dist/index.js"></script>
```

### Environment Configuration

```typescript
const client = new PrivacyClient({
  rpcEndpoint: process.env.NEXT_PUBLIC_SOLANA_RPC,
  routingFeeBps: 10,
  maxHops: 3,
  timeoutSeconds: 30,
});
```

## Maintenance

### Updates

```bash
git pull
cargo build --release
systemctl restart privacy-router
```

### Health Checks

```bash
# Check service status
systemctl status privacy-router

# Test endpoint
curl http://localhost:8080/health
```

### Log Rotation

Configure logrotate:

```
/var/log/privacy-router/*.log {
    daily
    rotate 7
    compress
    delaycompress
    notifempty
    create 0640 privacy-router privacy-router
}
```
