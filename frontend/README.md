# NearFlow Frontend

React + Vite frontend for NearFlow blockchain monitoring dashboard.

## Development

```bash
# Install dependencies
npm install

# Start development server
npm run dev
```

The frontend will be available at `http://localhost:3000` and will proxy API requests to `http://localhost:8080`.

## Build

```bash
# Build for production
npm run build
```

The built files will be in the `dist/` directory.

## Production

The frontend is containerized with nginx. To build and run:

```bash
# Build Docker image
docker build -t nearflow-frontend .

# Run container
docker run -p 3000:80 nearflow-frontend
```

Or use docker-compose from the root directory:

```bash
docker compose up frontend
```

## Project Structure

```
frontend/
├── src/
│   ├── components/
│   │   ├── Navbar.jsx       # Navigation component
│   │   ├── LandingPage.jsx  # Landing page with project info
│   │   └── Dashboard.jsx    # Main dashboard with live monitoring
│   ├── App.jsx              # Main app component
│   ├── main.jsx             # Entry point
│   └── index.css            # Global styles
├── public/                  # Static assets
├── index.html               # HTML template
├── vite.config.js           # Vite configuration
└── Dockerfile               # Docker build file
```

## Features

- **Landing Page**: Project information, features, and quick start guide
- **Dashboard**: Real-time block monitoring with:
  - Live block stream
  - Metrics dashboard
  - Analytics charts (Chart.js)
  - Block details

## API Endpoints

The frontend connects to the backend API at `/api/stream` for Server-Sent Events.

