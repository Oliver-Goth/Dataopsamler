import { useState, useEffect, useCallback } from 'react';
import { Link } from 'react-router-dom';
import { apiService } from '../services/api';

export default function AddDevice() {
  const [code, setCode] = useState<string | null>(null);
  const [expiresAt, setExpiresAt] = useState<Date | null>(null);
  const [remaining, setRemaining] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const generateCode = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await apiService.generateRegistrationCode();
      setCode(res.registration_code);
      setExpiresAt(new Date(Date.now() + res.expires_in_seconds * 1000));
      setRemaining(res.expires_in_seconds);
    } catch {
      setError('Failed to generate registration code. Are you logged in?');
    } finally {
      setLoading(false);
    }
  }, []);

  // Countdown timer
  useEffect(() => {
    if (!expiresAt) return;
    const interval = setInterval(() => {
      const left = Math.max(0, Math.round((expiresAt.getTime() - Date.now()) / 1000));
      setRemaining(left);
      if (left <= 0) {
        clearInterval(interval);
        setCode(null);
        setExpiresAt(null);
      }
    }, 1000);
    return () => clearInterval(interval);
  }, [expiresAt]);

  const minutes = Math.floor(remaining / 60);
  const seconds = remaining % 60;

  return (
    <main style={{ fontFamily: 'system-ui, sans-serif', padding: '2rem', maxWidth: 600 }}>
      <Link to="/" style={{ color: '#555', textDecoration: 'none' }}>
        &larr; Back to Dashboard
      </Link>

      <h1 style={{ marginTop: '1rem' }}>Add Device</h1>
      <p style={{ color: '#666', lineHeight: 1.6 }}>
        Generate a one-time registration code, then enter it in the installer running on your
        Raspberry Pi. The code is valid for <strong>10 minutes</strong>.
      </p>

      {!code ? (
        <button
          onClick={generateCode}
          disabled={loading}
          style={{
            marginTop: '1.5rem',
            padding: '0.75rem 1.5rem',
            fontSize: '1rem',
            borderRadius: '6px',
            border: 'none',
            background: '#0070f3',
            color: 'white',
            cursor: loading ? 'wait' : 'pointer',
          }}
        >
          {loading ? 'Generating...' : 'Generate Registration Code'}
        </button>
      ) : (
        <div
          style={{
            marginTop: '1.5rem',
            padding: '2rem',
            border: '2px solid #0070f3',
            borderRadius: '12px',
            textAlign: 'center',
          }}
        >
          <p style={{ margin: 0, color: '#666', fontSize: '0.875rem' }}>Registration Code</p>
          <p
            style={{
              margin: '0.5rem 0',
              fontSize: '2rem',
              fontFamily: 'monospace',
              fontWeight: 700,
              letterSpacing: '0.15em',
              color: '#0070f3',
              userSelect: 'all',
            }}
          >
            {code}
          </p>
          <p style={{ margin: 0, color: remaining < 60 ? '#e00' : '#666', fontSize: '0.875rem' }}>
            Expires in {minutes}:{seconds.toString().padStart(2, '0')}
          </p>
        </div>
      )}

      {error && <p style={{ color: '#e00', marginTop: '1rem' }}>{error}</p>}

      <section
        style={{ marginTop: '2rem', padding: '1.5rem', background: '#f9f9f9', borderRadius: '8px' }}
      >
        <h3 style={{ margin: '0 0 0.5rem' }}>How to use</h3>
        <ol style={{ lineHeight: 1.8, color: '#444', paddingLeft: '1.25rem' }}>
          <li>
            Click <strong>Generate Registration Code</strong> above.
          </li>
          <li>
            On your Raspberry Pi, run:
            <br />
            <code style={{ background: '#eee', padding: '2px 6px', borderRadius: 4 }}>
              curl -sSL
              https://github.com/Oliver-Goth/Dataopsamler/releases/latest/download/install.sh | sudo
              bash
            </code>
          </li>
          <li>When prompted, enter the registration code shown above.</li>
          <li>The installer will register the device automatically.</li>
        </ol>
      </section>

      {code && (
        <button
          onClick={generateCode}
          style={{
            marginTop: '1rem',
            padding: '0.5rem 1rem',
            borderRadius: '4px',
            border: '1px solid #ccc',
            background: 'white',
            cursor: 'pointer',
          }}
        >
          Generate New Code
        </button>
      )}
    </main>
  );
}
