<script setup>
import { ref, onMounted } from 'vue';
import { fetchPosts } from './api.js';

const posts = ref([]);
const loading = ref(true);
const error = ref('');
const currentLang = ref('th');

const loadPosts = async () => {
  try {
    loading.value = true;
    posts.value = await fetchPosts(currentLang.value);
  } catch (e) {
    error.value = e.message;
  } finally {
    loading.value = false;
  }
};

onMounted(loadPosts);
</script>

<template>
  <div class="container">
    <header>
      <h1>CMS Posts</h1>
      <nav>
        <button @click="currentLang='th'; loadPosts()" :class="{ active: currentLang === 'th' }">ไทย</button>
        <button @click="currentLang='en'; loadPosts()" :class="{ active: currentLang === 'en' }">English</button>
      </nav>
    </header>

    <main>
      <div v-if="loading" class="loading">Loading...</div>
      <div v-else-if="error" class="error">{{ error }}</div>
      <section v-else class="posts">
        <article v-for="post in posts" :key="post.post.id" class="post">
          <h2>{{ post.title }}</h2>
          <p class="meta">
            <span class="slug">{{ post.post.slug }}</span>
            <span class="type">{{ post.post.post_type }}</span>
            <span class="status">{{ post.post.status }}</span>
          </p>
          <div class="content" v-html="post.content"></div>
        </article>
      </section>
    </main>
  </div>
</template>

<style scoped>
.container {
  max-width: 800px;
  margin: 0 auto;
  padding: 2rem 1rem;
  font-family: system-ui, sans-serif;
}
header {
  margin-bottom: 2rem;
}
nav {
  margin-top: 0.5rem;
}
nav button {
  margin-right: 0.5rem;
  padding: 0.25rem 0.75rem;
  border: 1px solid #ddd;
  background: #f9f9f9;
  border-radius: 4px;
  cursor: pointer;
}
nav button.active {
  background: #007bff;
  color: white;
  border-color: #007bff;
}
.loading, .error {
  text-align: center;
  font-size: 1.2rem;
  color: #666;
}
.error {
  color: #d00;
}
.posts {
  display: flex;
  flex-direction: column;
  gap: 2rem;
}
.post {
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  padding: 1.5rem;
  background: #fff;
}
.post h2 {
  margin-top: 0;
  color: #111;
}
.meta {
  font-size: 0.85rem;
  color: #666;
  margin-bottom: 1rem;
}
.meta span {
  margin-right: 1rem;
}
.slug::before { content: "slug: "; }
.type::before { content: "type: "; }
.status::before { content: "status: "; }
.content {
  line-height: 1.6;
}
</style>
