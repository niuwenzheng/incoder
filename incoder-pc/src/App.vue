<template>
  <el-container class="app">

    <!-- 页面内容 -->
    <el-main class="container">
      <div>
        <DataManagement />
      </div>
    </el-main>
  </el-container>
</template>

<script setup lang="ts">
import DataManagement from "./pages/data/index.vue";

</script>
<style scoped>
/* 全局样式 */
:root {
  font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 24px;
  font-weight: 400;

  color: #0f0f0f;
  background-color: #f6f6f6;

  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  -webkit-text-size-adjust: 100%;
}

/* 应用容器 */
.app {
  min-height: 100vh;
}

/* 导航栏样式 */
.navbar {
  background-color: #2c3e50 !important;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
  padding: 0;
}

.nav-container {
  max-width: 1200px;
  margin: 0 auto;
  padding: 0 20px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: 60px;
}

.nav-title {
  color: #ffffff;
  font-size: 1.5rem;
  font-weight: 600;
  margin: 0;
  white-space: nowrap;
}

.nav-menu {
  border-bottom: none !important;
  background-color: transparent !important;
}

/* 主容器 */
.container {
  padding: 20px;
  background-color: #f6f6f6;
  min-height: calc(100vh - 60px);
}

.page-content {
  width: 100%;
  max-width: 1200px;
  margin: 0 auto;
}

/* 卡片样式 */
.info-card,
.qrcode-card {
  margin-bottom: 20px;
  border-radius: 12px;
}

.card-header {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 1.1rem;
  font-weight: 600;
}

.card-header .el-icon {
  font-size: 1.2rem;
}

/* 网络信息内容 */
.info-content {
  padding: 10px 0;
}

/* 消息样式 */
.message {
  margin-top: 15px;
}

/* 二维码样式 */
.qrcode-container {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 10px 0;
}

.qrcode-text {
  margin-top: 15px;
  color: #666;
  font-size: 0.9rem;
  text-align: center;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .nav-container {
    padding: 0 10px;
    flex-direction: column;
    height: auto;
    padding: 15px 10px;
  }

  .nav-title {
    margin-bottom: 10px;
  }

  .nav-menu {
    width: 100%;
    justify-content: center;
  }

  .container {
    padding: 10px;
  }

  .page-content {
    margin: 0;
  }
}

@media (max-width: 480px) {
  .nav-menu {
    flex-wrap: wrap;
  }

  .el-menu-item {
    min-width: auto;
    padding: 0 15px;
  }
}

/* 深色模式适配 */
@media (prefers-color-scheme: dark) {
  :root {
    color: #f6f6f6;
    background-color: #2f2f2f;
  }

  .container {
    background-color: #2f2f2f;
  }
}
</style>