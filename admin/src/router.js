import { createRouter, createWebHistory } from 'vue-router';
import { useAuthStore } from './stores/auth';

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/login',
      name: 'Login',
      component: () => import('./views/Login.vue'),
    },
    {
      path: '/',
      name: 'Dashboard',
      component: () => import('./views/Dashboard.vue'),
      meta: { requiresAuth: true },
      children: [
        {
          path: 'posts',
          name: 'PostList',
          component: () => import('./views/posts/PostList.vue'),
        },
        {
          path: 'posts/new',
          name: 'PostCreate',
          component: () => import('./views/posts/PostEdit.vue'),
        },
        {
          path: 'posts/edit/:id',
          name: 'PostEdit',
          component: () => import('./views/posts/PostEdit.vue'),
        },
      ],
    },
  ],
});

router.beforeEach((to, from, next) => {
  const auth = useAuthStore();
  if (to.meta.requiresAuth && !auth.isAuthenticated) {
    next('/login');
  } else {
    next();
  }
});

export default router;
