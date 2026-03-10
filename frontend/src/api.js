const base = import.meta.env.VITE_API_URL || 'http://localhost:8080';

export async function fetchPosts(lang = 'th') {
  const res = await fetch(`${base}/api/posts?lang=${lang}`);
  if (!res.ok) throw new Error('Failed to fetch posts');
  return res.json();
}

export async function fetchPost(slug, lang = 'th') {
  const res = await fetch(`${base}/api/posts/${slug}?lang=${lang}`);
  if (!res.ok) throw new Error('Failed to fetch post');
  return res.json();
}
