# NearFlow

Real-time Server-Sent Events (SSE) stream for NEAR blockchain blocks. Powered by [neardata.xyz](https://neardata.xyz).

## Quick Start

**All-in-one Backend (Docker):**
```bash
cd server
docker compose down  # Clean up existing containers (if any)
docker compose up -d redis ingester backend
```
- Backend API: http://localhost:8080
- Frontend (Production): https://nearflow-frontend.pages.dev
- Backend API (Production): https://nearflow-backend.fly.dev

**Run separately (Development):**

**Backend (Rust):**
```bash
# Start Redis
docker run -d -p 6379:6379 redis:8-alpine

# Run ingester (in one terminal)
cd server
MODE=ingester REDIS_URL=redis://localhost:6379 cargo run --release

# Run server (in another terminal)
cd server
MODE=server REDIS_URL=redis://localhost:6379 BIND_PORT=8080 cargo run --release
```

**Frontend (React):**
```bash
cd frontend
npm install
npm run dev
```
Frontend runs on http://localhost:5173 (Vite default)

## Deployment

**Frontend (Cloudflare Pages):**

The frontend is deployed to Cloudflare Pages. 

**Live URL:** https://nearflow-frontend.pages.dev

**Deploy manually:**
```bash
cd frontend
# First, authenticate with Cloudflare (opens browser)
npx wrangler login

# Build and deploy
npm run deploy
# Or use the production script
npm run deploy:prod
```

**Environment Variables:**
- Set `VITE_API_URL` in Cloudflare Pages dashboard if your backend URL differs from the default (`https://nearflow-backend.fly.dev`)

## API Usage

**Stream blocks (SSE):**
```bash
# Local development
curl -N http://localhost:8080/api/stream

# Production
curl -N https://nearflow-backend.fly.dev/api/stream
```

**JavaScript:**
```javascript
// Local development
const eventSource = new EventSource("http://localhost:8080/api/stream")

// Production (using deployed backend)
const eventSource = new EventSource("https://nearflow-backend.fly.dev/api/stream")

eventSource.addEventListener("block", (event) => {
  const block = JSON.parse(event.data)
  console.log("Block", event.lastEventId, block)
})
```

**Resume from block height:**
```bash
# Local development
curl -N "http://localhost:8080/api/stream?from_height=170727400"

# Production
curl -N "https://nearflow-backend.fly.dev/api/stream?from_height=170727400"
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
- **Redis-backed buffer** - 1000 recent blocks cached

## Configuration

| Variable        | Description                          | Default                            |
| --------------- | ------------------------------------ | ---------------------------------- |
| `MODE`          | Runtime mode: `ingester` or `server` | **Required**                       |
| `REDIS_URL`     | Redis connection URL                 | `redis://localhost:6379`           |
| `NEARDATA_BASE` | neardata.xyz API base URL            | `https://mainnet.neardata.xyz`     |
| `POLL_RETRY_MS` | Milliseconds between finality checks | `1000`                             |
| `BIND_PORT`     | Server bind port                     | `8080`                             |
| `RUST_LOG`      | Log level                            | `nearflow=info,tower_http=info`    |

## Troubleshooting

**Container name conflict:**
```bash
# Option 1: Clean up and restart (recommended)
cd server
docker compose down
docker compose up -d redis ingester backend

# Option 2: Force recreate containers
docker compose up -d --force-recreate redis ingester backend

# Option 3: Remove specific container manually
docker rm -f nearflow-redis nearflow-ingester nearflow-backend
docker compose up -d redis ingester backend
```

**Stop all services:**
```bash
cd server
docker compose down
```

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
              │ - 1000 blocks│
              └──────────────┘
```

## License

MIT

## Credits

Built with [axum](https://github.com/tokio-rs/axum), [tokio](https://tokio.rs/), [redis-rs](https://github.com/redis-rs/redis-rs), [async-graphql](https://async-graphql.github.io/async-graphql/), and [neardata.xyz](https://neardata.xyz).
