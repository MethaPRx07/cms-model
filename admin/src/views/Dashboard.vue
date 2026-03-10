<template>
  <div class="admin-layout">
    <aside class="sidebar">
      <div class="logo">
        <span class="icon">CMS</span>
        <strong>Admin Panel</strong>
      </div>
      
      <nav class="menu">
        <router-link to="/" class="menu-item" exact-active-class="active">
          Dashboard
        </router-link>
        <router-link to="/posts" class="menu-item" active-class="active">
          Posts & Products
        </router-link>
      </nav>
      
      <div class="footer">
        <button @click="logout" class="logout-btn">Logout</button>
      </div>
    </aside>
    
    <main class="content">
      <router-view />
    </main>
  </div>
</template>

<script setup>
import { useRouter } from 'vue-router';
import { useAuthStore } from '../stores/auth';

const router = useRouter();
const auth = useAuthStore();

const logout = () => {
  auth.logout();
  router.push('/login');
};
</script>

<style scoped>
.admin-layout {
  display: flex;
  height: 100vh;
}
.sidebar {
  width: 260px;
  background: white;
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
}
.logo {
  padding: 32px 24px;
  display: flex;
  align-items: center;
  gap: 12px;
}
.icon {
  background: var(--primary);
  color: white;
  padding: 4px 8px;
  border-radius: 6px;
  font-weight: bold;
  font-size: 12px;
}
.menu {
  flex: 1;
  padding: 0 16px;
}
.menu-item {
  display: block;
  padding: 12px 16px;
  border-radius: 8px;
  color: var(--text-muted);
  text-decoration: none;
  font-weight: 500;
  margin-bottom: 4px;
  transition: all 0.2s;
}
.menu-item:hover, .menu-item.active {
  background: #f1f5f9;
  color: var(--primary);
}
.footer {
  padding: 24px;
  border-top: 1px solid var(--border);
}
.logout-btn {
  width: 100%;
  padding: 8px;
  color: #ef4444;
  font-weight: 600;
  text-align: left;
}
.content {
  flex: 1;
  overflow-y: auto;
  padding: 40px;
}
</style>
