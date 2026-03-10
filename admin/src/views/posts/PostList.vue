<template>
  <div class="animate-fade">
    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 32px;">
      <h1>Posts & Products</h1>
      <router-link to="/posts/new" class="btn-primary" style="text-decoration: none;">+ Create New</router-link>
    </div>
    
    <div class="card" style="padding: 0; overflow: hidden;">
      <table class="data-table">
        <thead>
          <tr>
            <th>Type</th>
            <th>Title (TH/EN)</th>
            <th>Page/Section</th>
            <th>Status</th>
            <th>Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="loading">
            <td colspan="5" style="text-align: center; padding: 40px;">Loading posts...</td>
          </tr>
          <tr v-else-if="posts.length === 0">
            <td colspan="5" style="text-align: center; padding: 40px;">No posts found.</td>
          </tr>
          <tr v-for="item in posts" :key="item.post.id">
            <td><span class="badge">{{ item.post.post_type }}</span></td>
            <td>
              <div><strong>{{ getTitle(item, 'th') }}</strong></div>
              <div style="font-size: 12px; color: var(--text-muted);">{{ getTitle(item, 'en') }}</div>
            </td>
            <td>
              <div style="font-size: 13px;">{{ item.post.page_key }}</div>
              <div style="font-size: 11px; color: var(--text-muted);">{{ item.post.section_key }}</div>
            </td>
            <td>
              <span class="status-dot" :class="item.post.status"></span>
              {{ item.post.status }}
            </td>
            <td>
              <router-link :to="`/posts/edit/${item.post.id}`" style="color: var(--primary); font-weight: 500; text-decoration: none; margin-right: 16px;">Edit</router-link>
              <button @click="deletePost(item.post.id)" style="color: #ef4444; font-weight: 500;">Delete</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue';
import { apiFetch } from '../../lib/apiFetch';

const posts = ref([]);
const loading = ref(true);

const fetchPosts = async () => {
  loading.value = true;
  try {
    const res = await apiFetch('/api/admin/posts');
    if (res.ok) {
      posts.value = await res.json();
    }
  } catch (err) {
    console.error(err);
  } finally {
    loading.value = false;
  }
};

const getTitle = (item, lang) => {
  const trans = item.translations.find(t => t.language_code === lang);
  return trans ? trans.title : '-';
};

const deletePost = async (id) => {
  if (!confirm('Are you sure you want to delete this post?')) return;
  
  try {
    const res = await apiFetch(`/api/admin/posts/${id}`, {
      method: 'DELETE'
    });
    if (res.ok) {
      fetchPosts();
    }
  } catch (err) {
    alert('Failed to delete');
  }
};

onMounted(fetchPosts);
</script>

<style scoped>
.data-table {
  width: 100%;
  border-collapse: collapse;
}
th {
  background: #f8fafc;
  text-align: left;
  padding: 16px 24px;
  font-size: 12px;
  text-transform: uppercase;
  color: var(--text-muted);
  font-weight: 600;
  border-bottom: 1px solid var(--border);
}
td {
  padding: 16px 24px;
  border-bottom: 1px solid var(--border);
}
.badge {
  background: #eef2ff;
  color: var(--primary);
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
}
.status-dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  margin-right: 6px;
}
.status-dot.published { background: #10b981; }
.status-dot.draft { background: #f59e0b; }
</style>
