/**
 * API service for communicating with the backend.
 *
 * Base URL is configured via VITE_API_URL environment variable.
 */

const API_BASE = import.meta.env.VITE_API_URL || 'http://localhost:8000/api/v1';

interface TokenResponse {
  access_token: string;
  token_type: string;
}

interface DeviceReading {
  device_id: string;
  timestamp: string;
  total_energy: number;
  power: number;
  voltage_ln: number;
  frequency: number;
  [key: string]: unknown;
}

interface RegistrationCodeResponse {
  registration_code: string;
  expires_in_seconds: number;
}

function getAuthHeaders(): Record<string, string> {
  const token = localStorage.getItem('access_token');
  return token ? { Authorization: `Bearer ${token}` } : {};
}

export const apiService = {
  /**
   * Login and obtain JWT token.
   */
  async login(username: string, password: string): Promise<TokenResponse> {
    const body = new URLSearchParams({ username, password, grant_type: 'password' });
    const res = await fetch(`${API_BASE}/auth/token`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body,
    });
    if (!res.ok) throw new Error('Login failed');
    return res.json();
  },

  /**
   * Fetch device readings from the backend.
   */
  async getDeviceData(deviceId?: string, limit = 50): Promise<DeviceReading[]> {
    const params = new URLSearchParams({ limit: String(limit) });
    if (deviceId) params.set('device_id', deviceId);

    const res = await fetch(`${API_BASE}/device/data?${params}`, {
      headers: getAuthHeaders(),
    });
    if (!res.ok) throw new Error('Failed to fetch device data');
    return res.json();
  },

  /**
   * Generate a temporary registration code for provisioning a new device.
   * The code is valid for 10 minutes.
   */
  async generateRegistrationCode(): Promise<RegistrationCodeResponse> {
    const res = await fetch(`${API_BASE}/devices/code`, {
      method: 'POST',
      headers: { ...getAuthHeaders(), 'Content-Type': 'application/json' },
    });
    if (!res.ok) throw new Error('Failed to generate registration code');
    return res.json();
  },

  /**
   * Health check.
   */
  async healthCheck(): Promise<{ status: string }> {
    const res = await fetch(`${API_BASE}/health`);
    return res.json();
  },
};
