<template>
  <div class="page-container">
    <div class="header">
      <h1 class="app-title">Incoder</h1>
      <p class="app-subtitle">数据录入助手</p>
    </div>

    <ServerComponent />

    <div class="action-section">
      <button class="start-btn" @click="toCoder">
        <span class="btn-text">开始录入</span>
      </button>
    </div>

    <div class="footer">
      <span class="footer-text">扫码录入 · 高效便捷</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from 'vue-router'
import ServerComponent from '../../components/ServerComponent.vue'

const router = useRouter()

const toCoder = () => {
  router.push('/coder')
}
</script>

<style scoped>
.page-container {
  padding: 40px 24px;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  background: linear-gradient(180deg, #667eea 0%, #764ba2 100%);
}

.header {
  text-align: center;
  margin-bottom: 40px;
}

.app-title {
  font-size: 36px;
  font-weight: bold;
  color: #ffffff;
  letter-spacing: 2px;
  text-shadow: 0 4px 8px rgba(0, 0, 0, 0.15);
}

.app-subtitle {
  display: block;
  margin-top: 8px;
  font-size: 16px;
  color: rgba(255, 255, 255, 0.85);
  font-weight: 400;
}

.action-section {
  margin-top: 24px;
}

.start-btn {
  background: linear-gradient(135deg, #ffffff 0%, #f8f9fa 100%);
  border: none;
  border-radius: 16px;
  padding: 20px 32px;
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: center;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.15);
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  width: 100%;
  position: relative;
  overflow: hidden;
  cursor: pointer;
}

.start-btn::after {
  content: '';
  position: absolute;
  top: 50%;
  left: 50%;
  width: 0;
  height: 0;
  border-radius: 50%;
  background: rgba(102, 126, 234, 0.3);
  transform: translate(-50%, -50%);
  transition: width 0.6s ease, height 0.6s ease;
}

.start-btn:active::after {
  width: 300px;
  height: 300px;
}

.start-btn:active {
  transform: scale(0.98) translateY(2px);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.1);
}

.start-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.2);
}

.btn-text {
  font-size: 18px;
  font-weight: bold;
  color: #667eea;
}

.footer {
  margin-top: auto;
  padding-top: 40px;
  text-align: center;
}

.footer-text {
  font-size: 13px;
  color: rgba(255, 255, 255, 0.6);
  position: relative;
  display: inline-block;
}

.footer-text::before,
.footer-text::after {
  content: '';
  position: absolute;
  top: 50%;
  width: 30px;
  height: 1px;
  background: rgba(255, 255, 255, 0.4);
}

.footer-text::before {
  left: -40px;
}

.footer-text::after {
  right: -40px;
}
</style>
