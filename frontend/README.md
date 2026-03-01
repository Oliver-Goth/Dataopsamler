# Frontend — IoT Platform Dashboard

React + TypeScript + Vite dashboard for the IoT electricity monitoring platform.

## Architecture

```
frontend/
├── public/              # Static assets
├── src/
│   ├── App.tsx          # Root component with routing
│   ├── main.tsx         # Entry point
│   ├── pages/
│   │   ├── Dashboard.tsx
│   │   └── Login.tsx
│   ├── services/
│   │   └── api.ts       # Backend API client
│   └── styles/
│       └── globals.css  # Global styles
├── index.html           # Vite HTML entry
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## Quick Start

```bash
# Install dependencies
npm install

# Run development server
npm run dev
```

The dashboard will be available at `http://localhost:5173`.

## Environment Variables

Create a `.env` file in this directory:

```
VITE_API_URL=http://localhost:8000/api/v1
```

| Variable       | Description          | Default                        |
| -------------- | -------------------- | ------------------------------ |
| `VITE_API_URL` | Backend API base URL | `http://localhost:8000/api/v1` |

## Routes

- `/` — Dashboard with device readings (authenticated)
- `/login` — Login form to obtain JWT token

## Status

This is a scaffold. Planned features:

- Real-time charts for power, voltage, energy
- Device management table
- Historical data views
- User settings
