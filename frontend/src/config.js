// API Configuration
export const API_URL = import.meta.env.VITE_API_URL || 'https://nearflow-backend.fly.dev'

export const API_ENDPOINTS = {
  stream: `${API_URL}/api/stream`,
  graphql: `${API_URL}/api/graphql`,
  graphiql: `${API_URL}/api/graphiql`,
  websocket: `${API_URL.replace('https://', 'wss://').replace('http://', 'ws://')}/api/ws`,
  health: `${API_URL}/api/healthz`
}

