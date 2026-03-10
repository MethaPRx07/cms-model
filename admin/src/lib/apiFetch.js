import { useAuthStore } from '../stores/auth';

export const apiFetch = async (path, options = {}) => {
  const base = (import.meta.env.VITE_API_URL || '').replace(/\/$/, '');
  const url = `${base}${path.startsWith('/') ? '' : '/'}${path}`;

  const auth = useAuthStore();

  const headers = new Headers(options.headers || {});
  if (!headers.has('Content-Type') && options.body) {
    headers.set('Content-Type', 'application/json');
  }
  if (auth.token && !headers.has('Authorization')) {
    headers.set('Authorization', `Bearer ${auth.token}`);
  }

  const res = await fetch(url, {
    ...options,
    headers,
  });

  if (res.status === 401) {
    auth.logout();
  }

  return res;
};
