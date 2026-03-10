<template>
  <div class="animate-fade">
    <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 32px;">
      <h1>{{ isEdit ? 'Edit Post' : 'Create New Post' }}</h1>
      <div style="display: flex; gap: 12px;">
        <button @click="$router.push('/posts')" class="btn-secondary">Cancel</button>
        <button @click="savePost" class="btn-primary" :disabled="saving">
          {{ saving ? 'Saving...' : 'Save Post' }}
        </button>
      </div>
    </div>

    <div class="editor-grid">
      <div class="main-form">
        <div class="card" style="margin-bottom: 24px;">
          <div class="tabs">
            <button v-for="lang in languages" :key="lang.code" 
                    :class="['tab-btn', { active: currentLang === lang.code }]"
                    @click="currentLang = lang.code">
              {{ lang.name }}
            </button>
          </div>
          
          <div class="tab-content" v-for="lang in languages" :key="lang.code" v-show="currentLang === lang.code">
            <div style="margin-bottom: 20px;">
              <label>Title ({{ lang.code.toUpperCase() }})</label>
              <input v-model="translations[lang.code].title" placeholder="Enter title..." />
            </div>
            <div>
              <label>Content ({{ lang.code.toUpperCase() }})</label>
              <textarea v-model="translations[lang.code].content" rows="10" placeholder="Enter content..."></textarea>
            </div>
          </div>
        </div>

        <div class="card">
          <h3>Advanced Data (JSON Meta)</h3>
          <p style="font-size: 13px; color: var(--text-muted); margin-bottom: 16px;">
            Custom fields like price, sku, or external links.
          </p>
          <textarea v-model="metaDataString" rows="6" placeholder='{ "price": 990, "sku": "PROD-001" }' style="font-family: monospace;"></textarea>
          <p v-if="metaError" style="color: #ef4444; font-size: 12px; margin-top: 8px;">Invalid JSON format</p>
        </div>
      </div>

      <aside class="sidebar-form">
        <div class="card">
          <div style="margin-bottom: 20px;">
            <label>Slug (URL)</label>
            <input v-model="post.slug" placeholder="product-name-01" />
          </div>
          <div style="margin-bottom: 20px;">
            <label>Post Type</label>
            <select v-model="post.post_type">
              <option value="post">Standard Post</option>
              <option value="product">Product</option>
              <option value="page">Static Page</option>
            </select>
          </div>
          <div style="margin-bottom: 20px;">
            <label>Page Key</label>
            <input v-model="post.page_key" placeholder="home" />
          </div>
          <div style="margin-bottom: 20px;">
            <label>Sort Order</label>
            <input v-model.number="post.sort_order" type="number" />
          </div>
          <div>
            <label>Status</label>
            <select v-model="post.status">
              <option value="draft">Draft</option>
              <option value="published">Published</option>
            </select>
          </div>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted, computed } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { apiFetch } from '../../lib/apiFetch';

const route = useRoute();
const router = useRouter();

const isEdit = computed(() => !!route.params.id);
const saving = ref(false);
const currentLang = ref('th');
const metaDataString = ref('{}');
const metaError = ref(false);

const languages = [
  { code: 'th', name: 'Thai' },
  { code: 'en', name: 'English' }
];

const post = reactive({
  slug: '',
  post_type: 'post',
  sort_order: 0,
  page_key: '',
  section_key: '',
  status: 'draft',
});

const translations = reactive({
  th: { title: '', content: '' },
  en: { title: '', content: '' }
});

const loadPost = async () => {
  if (!isEdit.value) return;
  
  try {
    const res = await apiFetch(`/api/admin/posts/${route.params.id}`);
    if (res.ok) {
      const data = await res.json();
      Object.assign(post, data.post);
      metaDataString.value = JSON.stringify(data.post.meta_data || {}, null, 2);
      
      data.translations.forEach(t => {
        if (translations[t.language_code]) {
          translations[t.language_code].title = t.title;
          translations[t.language_code].content = t.content;
        }
      });
    }
  } catch (err) {
    console.error('Failed to load post', err);
  }
};

const savePost = async () => {
  metaError.value = false;
  let meta_data = {};
  
  try {
    meta_data = JSON.parse(metaDataString.value);
  } catch (e) {
    metaError.value = true;
    return;
  }

  saving.value = true;
  
  const payload = {
    ...post,
    meta_data,
    translations: Object.keys(translations).map(lang => ({
      language_code: lang,
      ...translations[lang]
    }))
  };

  try {
    const url = isEdit.value ? `/api/admin/posts/${route.params.id}` : '/api/admin/posts';
    const res = await apiFetch(url, {
      method: isEdit.value ? 'PUT' : 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    });

    if (res.ok) {
      router.push('/posts');
    } else {
      const err = await res.text();
      alert('Error saving post: ' + err);
    }
  } catch (err) {
    alert('Network error');
  } finally {
    saving.value = false;
  }
};

onMounted(loadPost);
</script>

<style scoped>
.editor-grid {
  display: grid;
  grid-template-columns: 1fr 320px;
  gap: 32px;
}
.tabs {
  display: flex;
  gap: 8px;
  margin-bottom: 24px;
  border-bottom: 1px solid var(--border);
}
.tab-btn {
  padding: 8px 16px;
  color: var(--text-muted);
  font-weight: 600;
  border-bottom: 2px solid transparent;
}
.tab-btn.active {
  color: var(--primary);
  border-bottom-color: var(--primary);
}
label {
  display: block;
  margin-bottom: 8px;
  font-size: 13px;
  font-weight: 600;
}
h3 { margin-bottom: 12px; }
.btn-secondary {
  padding: 10px 20px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  font-weight: 600;
  color: var(--text-main);
  background: white;
}
</style>
