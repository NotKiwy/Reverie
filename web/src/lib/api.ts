const BASE = import.meta.env.VITE_API_URL ?? '/api';

async function __do_req<T>(path: string, opts: RequestInit, tok: string | null): Promise<Response> {
  return fetch(`${BASE}${path}`, {
    headers: {
      'Content-Type': 'application/json',
      ...(tok ? { Authorization: `Bearer ${tok}` } : {}),
      ...(opts.headers ?? {}),
    },
    ...opts,
  });
}

async function __req<T>(path: string, opts: RequestInit = {}): Promise<T> {
  const _ls = typeof localStorage !== 'undefined' ? localStorage : null;
  let _tok = _ls?.getItem('access_token') ?? null;

  let _res = await __do_req<T>(path, opts, _tok);

  if (_res.status === 401) {
    const _rt = _ls?.getItem('refresh_token');
    if (_rt) {
      try {
        const _r = await fetch(`${BASE}/auth/refresh`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ refresh_token: _rt }),
        });
        if (_r.ok) {
          const _d = await _r.json();
          _ls?.setItem('access_token', _d.access_token);
          _ls?.setItem('refresh_token', _d.refresh_token);
          _tok = _d.access_token;
          _res = await __do_req<T>(path, opts, _tok);
        }
      } catch { /* fall through to error below */ }
    }
  }

  if (!_res.ok) {
    const _err = await _res.json().catch(() => ({ error: _res.statusText }));
    throw new Error(_err.error ?? 'request failed');
  }

  if (_res.status === 204) return undefined as T;
  return _res.json();
}

export interface Room {
  id: string;
  name: string;
  description: string | null;
  host_id: string;
  host_username: string;
  video_url: string | null;
  is_public: boolean;
  member_count: number;
  created_at: string;
}

export interface RoomMember {
  user_id: string;
  username: string;
  avatar_url: string | null;
  joined_at: string;
  is_host: boolean;
}

export interface RoomDetail extends Room {
  members: RoomMember[];
}

export const api = {
  auth: {
    register: (body: { username: string; email: string; password: string }) =>
      __req<{ access_token: string; refresh_token: string; user: unknown }>(
        '/auth/register', { method: 'POST', body: JSON.stringify(body) }
      ),
    login: (body: { email: string; password: string }) =>
      __req<{ access_token: string; refresh_token: string; user: unknown }>(
        '/auth/login', { method: 'POST', body: JSON.stringify(body) }
      ),
    refresh: (body: { refresh_token: string }) =>
      __req<{ access_token: string; refresh_token: string; user: unknown }>(
        '/auth/refresh', { method: 'POST', body: JSON.stringify(body) }
      ),
  },
  oauth: {
    google: () => { window.location.href = `${BASE}/auth/oauth/google`; },
    github: () => { window.location.href = `${BASE}/auth/oauth/github`; },
  },
  rooms: {
    list: (params?: { limit?: number; offset?: number }) => {
      const _q = new URLSearchParams();
      if (params?.limit  != null) _q.set('limit',  String(params.limit));
      if (params?.offset != null) _q.set('offset', String(params.offset));
      const _qs = _q.toString();
      return __req<Room[]>(`/rooms${_qs ? `?${_qs}` : ''}`);
    },
    get: (id: string) => __req<RoomDetail>(`/rooms/${id}`),
    members: (id: string) => __req<RoomMember[]>(`/rooms/${id}/members`),
    create: (body: { name: string; description?: string; video_url?: string; is_public?: boolean }) =>
      __req<RoomDetail>('/rooms', { method: 'POST', body: JSON.stringify(body) }),
    update: (id: string, body: { name?: string; description?: string; video_url?: string; is_public?: boolean }) =>
      __req<{ id: string }>(`/rooms/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
    delete: (id: string) =>
      __req<void>(`/rooms/${id}`, { method: 'DELETE' }),
    join: (id: string) =>
      __req<void>(`/rooms/${id}/join`, { method: 'POST' }),
    leave: (id: string) =>
      __req<void>(`/rooms/${id}/leave`, { method: 'POST' }),
  },
  users: {
    me: () => __req<{ id: string; username: string; email: string; avatar_url: string | null }>('/users/me'),
    updateMe: (body: { username?: string; avatar_url?: string }) =>
      __req<{ id: string; username: string; email: string; avatar_url: string | null }>(
        '/users/me', { method: 'PATCH', body: JSON.stringify(body) }
      ),
  },
};
