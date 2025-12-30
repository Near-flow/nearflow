# NearFlow

Real-time Server-Sent Events (SSE) stream for NEAR blockchain blocks. Powered by [neardata.xyz](https://neardata.xyz).

## Quick Start

**Local Development (Docker):**
```bash
cd server
docker compose up -d redis ingester backend
```
- Backend API: http://localhost:8080
- Frontend: http://localhost:3000

> **Note:** This project is currently configured for local development only. Production URLs are not available.


## Development

**Backend:**
```bash
cd server
MODE=ingester REDIS_URL=redis://localhost:6379 cargo run --release  # Terminal 1
MODE=server REDIS_URL=redis://localhost:6379 cargo run --release  # Terminal 2
```

**Frontend:**
```bash
cd frontend
npm install
npm run dev
```

## Deployment

> **Note:** Deployment instructions are provided for reference, but production URLs are not currently configured or available. This project is set up for local development only.

**Backend to Fly.io:**
```powershell
cd server
flyctl auth login
.\deploy.ps1 -Both
```

**Frontend to Cloudflare Pages:**
```bash
cd frontend
npx wrangler login
npm run deploy:prod
```

See [server/DEPLOY.md](server/DEPLOY.md) for detailed deployment instructions.

## API Usage

**Stream blocks (SSE):**
```bash
curl -N http://localhost:8080/api/stream
```

**JavaScript:**
```javascript
const eventSource = new EventSource("http://localhost:8080/api/stream")
eventSource.addEventListener("block", (event) => {
  const block = JSON.parse(event.data)
  console.log("Block", event.lastEventId, block)
})
```

**Resume from block height:**
```bash
curl -N "http://localhost:8080/api/stream?from_height=170727400"
```

## API Endpoints

- `GET /api/stream` - SSE endpoint (query params: `from_height`, `contract`, `account`, `transaction_type`)
- `GET /ws` - WebSocket endpoint
- `POST /graphql` & `GET /graphiql` - GraphQL API
- `GET /api/healthz` - Health check

## Features

- **Real-time streaming** - SSE, WebSocket, and GraphQL endpoints
- **Automatic catch-up** - Resume from any block height
- **Filtering** - Filter by contract, account, or transaction type
- **AI anomaly detection** - Statistical analysis for unusual patterns
- **Finality guarantee** - Only streams finalized blocks
- **Horizontally scalable** - Scale servers independently with Redis
- **Optimized storage** - 100 recent blocks cached with minimal data

## Configuration

| Variable        | Description                          | Default                            |
| --------------- | ------------------------------------ | ---------------------------------- |
| `MODE`          | Runtime mode: `ingester` or `server` | **Required**                       |
| `REDIS_URL`     | Redis connection URL                 | `redis://localhost:6379`           |
| `NEARDATA_BASE` | neardata.xyz API base URL            | `https://mainnet.neardata.xyz`     |
| `BIND_PORT`     | Server bind port                     | `8080`                             |

## Architecture

```
┌──────────────┐              ┌──────────────┐
│  Ingester    │              │  Server (Nx) │
│  (1x)        │              │              │
│              │              │ - SSE        │
│ - Polls      │              │ - WebSocket  │
│   neardata   │              │ - GraphQL    │
│ - Publishes  │              │ - Filtering  │
│   to Redis   │              │ - AI Detect  │
└──────┬───────┘              └──────┬───────┘
       │                             │
       │      ┌──────────────┐       │
       └─────▶│    Redis     │◀──────┘
              │   Streams    │
              │ - 100 blocks │
              └──────────────┘
```

## License

MIT

## Credits

Built with [axum](https://github.com/tokio-rs/axum), [tokio](https://tokio.rs/), [redis-rs](https://github.com/redis-rs/redis-rs), [async-graphql](https://async-graphql.github.io/async-graphql/), and [neardata.xyz](https://neardata.xyz).
