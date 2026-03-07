import { Link } from 'react-router-dom';

export default function Dashboard() {
  return (
    <main style={{ fontFamily: 'system-ui, sans-serif', padding: '2rem' }}>
      <h1>IoT Platform Dashboard</h1>
      <p>Welcome to the electricity monitoring dashboard.</p>

      <Link
        to="/devices/add"
        style={{
          display: 'inline-block',
          marginTop: '1rem',
          padding: '0.5rem 1rem',
          borderRadius: '6px',
          border: 'none',
          background: '#0070f3',
          color: 'white',
          textDecoration: 'none',
          fontSize: '0.9rem',
        }}
      >
        + Add Device
      </Link>

      <section style={{ marginTop: '2rem' }}>
        <h2>Device Readings</h2>
        <p style={{ color: '#666' }}>
          Device data will be displayed here once the backend is connected.
        </p>
        {/* TODO: Fetch and display device readings from /api/v1/device/data */}
        <div
          style={{
            border: '1px dashed #ccc',
            borderRadius: '8px',
            padding: '2rem',
            textAlign: 'center',
            color: '#999',
            marginTop: '1rem',
          }}
        >
          📊 Charts and data tables placeholder
        </div>
      </section>

      <button
        onClick={() => {
          localStorage.removeItem('access_token');
          window.location.href = '/login';
        }}
        style={{
          marginTop: '2rem',
          padding: '0.5rem 1rem',
          borderRadius: '4px',
          border: '1px solid #ccc',
          background: 'white',
          cursor: 'pointer',
        }}
      >
        Logout
      </button>
    </main>
  );
}
