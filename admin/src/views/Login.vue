<template>
  <div class="login-container">
    <div class="card animate-fade login-card">
      <h2>CMS Admin Login</h2>
      <p style="margin-bottom: 24px; color: var(--text-muted);">Enter your credentials to access the dashboard</p>
      
      <form @submit.prevent="handleLogin">
        <div style="margin-bottom: 16px;">
          <label>Username</label>
          <input v-model="form.username" type="text" placeholder="admin" required />
        </div>
        
        <div style="margin-bottom: 24px;">
          <label>Password</label>
          <input v-model="form.password" type="password" placeholder="••••••••" required />
        </div>
        
        <button type="submit" class="btn-primary" style="width: 100%;" :disabled="loading">
          {{ loading ? 'Verifying...' : 'Sign In' }}
        </button>
        
        <p v-if="error" style="color: #ef4444; margin-top: 16px; font-size: 14px; text-align: center;">
          {{ error }}
        </p>
      </form>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive } from 'vue';
import { useRouter } from 'vue-router';
import { useAuthStore } from '../stores/auth';
import { apiFetch } from '../lib/apiFetch';

const router = useRouter();
const auth = useAuthStore();

const loading = ref(false);
const error = ref('');
const form = reactive({
  username: '',
  password: '',
});

const handleLogin = async () => {
  loading.value = true;
  error.value = '';
  
  try {
    const res = await apiFetch('/api/admin/auth/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(form),
    });
    
    const data = await res.json();
    
    if (res.ok) {
      auth.setToken(data.token);
      router.push('/');
    } else {
      error.value = data.error || 'Login failed';
    }
  } catch (err) {
    error.value = 'Cannot connect to server';
  } finally {
    loading.value = false;
  }
};
</script>

<style scoped>
.login-container {
  height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #f5f7fa 0%, #c3cfe2 100%);
}
.login-card {
  width: 400px;
}
h2 {
  margin-bottom: 8px;
}
label {
  display: block;
  margin-bottom: 6px;
  font-size: 14px;
  font-weight: 500;
}
</style>
