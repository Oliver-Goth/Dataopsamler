import { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { apiService } from '../services/api';

interface Reading {
  device_id: string;
  timestamp?: string;
  received_at?: string;
  total_energy: number;
  power: number;
  voltage_ln: number;
  frequency: number;
  [key: string]: unknown;
}

const POLL_MS = 10_000;

function formatTime(iso?: string): string {
  if (!iso) return '–';
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString();
}

function Sparkline({
  values,
  width = 320,
  height = 60,
}: {
  values: number[];
  width?: number;
  height?: number;
}) {
  if (values.length < 2) {
    return <div style={{ color: '#999', fontSize: '0.8rem' }}>Not enough data yet…</div>;
  }
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const step = width / (values.length - 1);
  const path = values
    .map(
      (v, i) =>
        `${i === 0 ? 'M' : 'L'} ${(i * step).toFixed(2)} ${(height - ((v - min) / span) * height).toFixed(2)}`,
    )
    .join(' ');
  return (
    <svg width={width} height={height} style={{ background: '#fafafa', borderRadius: 6 }}>
      <path d={path} stroke="#0070f3" strokeWidth={2} fill="none" />
    </svg>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div style={{ background: '#f7f9fc', padding: '0.75rem', borderRadius: 6 }}>
      <div
        style={{
          fontSize: '0.75rem',
          color: '#666',
          textTransform: 'uppercase',
          letterSpacing: 0.4,
        }}
      >
        {label}
      </div>
      <div style={{ fontSize: '1.25rem', fontWeight: 600, marginTop: 4 }}>{value}</div>
    </div>
  );
}

export default function Dashboard() {
  const [readings, setReadings] = useState<Reading[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;

    const load = async () => {
      try {
        const data = (await apiService.getDeviceData(undefined, 100)) as Reading[];
        if (!cancelled) {
          setReadings(data);
          setError(null);
        }
      } catch (err) {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : 'Failed to fetch data');
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    };

    load();
    const id = window.setInterval(load, POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, []);

  const devices = useMemo(() => {
    const map = new Map<string, Reading[]>();
    for (const r of readings) {
      const list = map.get(r.device_id) ?? [];
      list.push(r);
      map.set(r.device_id, list);
    }
    return Array.from(map.entries());
  }, [readings]);

  return (
    <main
      style={{
        fontFamily: 'system-ui, sans-serif',
        padding: '2rem',
        maxWidth: 1100,
        margin: '0 auto',
      }}
    >
      <header style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div>
          <h1 style={{ margin: 0 }}>IoT Platform Dashboard</h1>
          <p style={{ color: '#666', marginTop: 4 }}>
            Live electricity meter readings (auto-refresh every 10s)
          </p>
        </div>
        <div style={{ display: 'flex', gap: '0.5rem' }}>
          <Link
            to="/devices/add"
            style={{
              padding: '0.5rem 1rem',
              borderRadius: 6,
              background: '#0070f3',
              color: 'white',
              textDecoration: 'none',
              fontSize: '0.9rem',
            }}
          >
            + Add Device
          </Link>
          <button
            onClick={() => {
              localStorage.removeItem('access_token');
              window.location.href = '/login';
            }}
            style={{
              padding: '0.5rem 1rem',
              borderRadius: 6,
              border: '1px solid #ccc',
              background: 'white',
              cursor: 'pointer',
            }}
          >
            Logout
          </button>
        </div>
      </header>

      {loading && <p>Loading readings…</p>}
      {error && (
        <div
          style={{
            background: '#fee',
            border: '1px solid #fbb',
            padding: '0.75rem',
            borderRadius: 6,
            marginTop: '1rem',
          }}
        >
          ⚠ {error}
        </div>
      )}

      {!loading && devices.length === 0 && !error && (
        <div
          style={{
            border: '1px dashed #ccc',
            borderRadius: 8,
            padding: '2rem',
            textAlign: 'center',
            color: '#999',
            marginTop: '1rem',
          }}
        >
          No readings yet. Provision a device to start collecting data.
        </div>
      )}

      {devices.map(([deviceId, items]) => {
        const latest = items[0];
        const powerHistory = [...items].reverse().map((r) => Number(r.power) || 0);
        return (
          <section
            key={deviceId}
            style={{
              border: '1px solid #e5e5e5',
              borderRadius: 8,
              padding: '1rem 1.25rem',
              marginTop: '1.5rem',
              background: 'white',
            }}
          >
            <div
              style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline' }}
            >
              <h2 style={{ margin: 0 }}>{deviceId}</h2>
              <small style={{ color: '#888' }}>{items.length} readings</small>
            </div>

            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(4, 1fr)',
                gap: '1rem',
                marginTop: '0.75rem',
              }}
            >
              <Stat label="Power" value={`${latest.power.toFixed(1)} W`} />
              <Stat label="Voltage (L-N)" value={`${latest.voltage_ln.toFixed(1)} V`} />
              <Stat label="Frequency" value={`${latest.frequency.toFixed(2)} Hz`} />
              <Stat label="Total energy" value={`${latest.total_energy.toFixed(2)} kWh`} />
            </div>

            <div style={{ marginTop: '1rem' }}>
              <small style={{ color: '#666', display: 'block', marginBottom: 4 }}>
                Power trend (last {powerHistory.length} samples)
              </small>
              <Sparkline values={powerHistory} />
            </div>

            <details style={{ marginTop: '1rem' }}>
              <summary style={{ cursor: 'pointer', color: '#0070f3' }}>Raw readings</summary>
              <table
                style={{
                  width: '100%',
                  borderCollapse: 'collapse',
                  marginTop: '0.5rem',
                  fontSize: '0.85rem',
                }}
              >
                <thead>
                  <tr style={{ textAlign: 'left', borderBottom: '1px solid #ddd' }}>
                    <th style={{ padding: '4px 8px' }}>Timestamp</th>
                    <th style={{ padding: '4px 8px' }}>Power (W)</th>
                    <th style={{ padding: '4px 8px' }}>Voltage (V)</th>
                    <th style={{ padding: '4px 8px' }}>Frequency (Hz)</th>
                    <th style={{ padding: '4px 8px' }}>Energy (kWh)</th>
                  </tr>
                </thead>
                <tbody>
                  {items.slice(0, 20).map((r, idx) => (
                    <tr key={idx} style={{ borderBottom: '1px solid #f0f0f0' }}>
                      <td style={{ padding: '4px 8px' }}>
                        {formatTime(r.timestamp ?? r.received_at)}
                      </td>
                      <td style={{ padding: '4px 8px' }}>{r.power.toFixed(1)}</td>
                      <td style={{ padding: '4px 8px' }}>{r.voltage_ln.toFixed(1)}</td>
                      <td style={{ padding: '4px 8px' }}>{r.frequency.toFixed(2)}</td>
                      <td style={{ padding: '4px 8px' }}>{r.total_energy.toFixed(2)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </details>
          </section>
        );
      })}
    </main>
  );
}
