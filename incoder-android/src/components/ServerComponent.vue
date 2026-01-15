<template>
  <div class="server-card">
    <div class="card-header">
      <span class="card-title">服务器连接</span>
      <div class="status-badge" :class="serverHost ? 'connected' : 'disconnected'">
        <span class="status-dot" :class="serverHost ? 'connected' : 'disconnected'"></span>
        <span class="status-text">{{ serverHost ? '已连接' : '未连接' }}</span>
      </div>
    </div>

    <div v-if="serverHost" class="server-info">
      <span class="info-label">当前服务器</span>
      <span class="server-address">{{ serverHost }}</span>
      <button class="reset-btn" @click="scanQRCode">重新配置</button>
    </div>

    <div v-else class="scan-section">
      <div class="scan-icon-wrap">
        <span class="scan-icon">📱</span>
      </div>
      <span class="scan-hint">请扫描桌面软件的二维码完成配对</span>
      <button class="scan-btn" @click="scanQRCode">扫码连接</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useServerHost } from '../../composables/useServerHost'

const { serverHost, getServerHost, setServerHost } = useServerHost()

const scanQRCode = async () => {
  if (window.__TAURI__) {
    try {
      const result = await window.__TAURI__.barcodeScanner.scan()
      serverHost.value = result
      setServerHost(result)
    } catch (e) {
      console.error('Scan failed:', e)
    }
  } else {
    alert('扫码功能需要在移动设备上使用')
  }
}

onMounted(() => {
  getServerHost()
})
</script>

<style scoped>
.server-card {
  background-color: #ffffff;
  border-radius: 20px;
  padding: 24px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.12);
  margin-bottom: 24px;
}

.card-header {
  display: flex;
  flex-direction: row;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.card-title {
  font-size: 18px;
  font-weight: 700;
  color: #333333;
}

.status-badge {
  display: flex;
  flex-direction: row;
  align-items: center;
  padding: 6px 12px;
  border-radius: 20px;
}

.status-badge.connected {
  background-color: #e8f5e9;
}

.status-badge.disconnected {
  background-color: #ffebee;
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 4px;
  margin-right: 6px;
}

.status-dot.connected {
  background-color: #4caf50;
}

.status-dot.disconnected {
  background-color: #f44336;
}

.status-text {
  font-size: 12px;
  font-weight: 500;
}

.status-text.connected {
  color: #2e7d32;
}

.status-text.disconnected {
  color: #c62828;
}

.server-info {
  background-color: #f8f9fa;
  border-radius: 12px;
  padding: 16px;
}

.info-label {
  font-size: 12px;
  color: #999999;
  margin-bottom: 4px;
  display: block;
}

.server-address {
  font-size: 14px;
  color: #333333;
  font-weight: 500;
  word-break: break-all;
  display: block;
  margin-bottom: 12px;
}

.reset-btn {
  background-color: #ffffff;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  padding: 10px 16px;
  font-size: 14px;
  color: #666666;
  cursor: pointer;
  transition: all 0.3s ease;
}

.reset-btn:active {
  transform: translateY(2px);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.scan-section {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 20px 0;
}

.scan-icon-wrap {
  width: 80px;
  height: 80px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: 16px;
  box-shadow: 0 4px 16px rgba(102, 126, 234, 0.3);
}

.scan-icon {
  font-size: 36px;
}

.scan-hint {
  font-size: 14px;
  color: #666666;
  margin-bottom: 20px;
  line-height: 1.5;
  text-align: center;
  padding: 0 20px;
}

.scan-btn {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 12px;
  padding: 14px 32px;
  transition: all 0.3s ease;
  color: #ffffff;
  font-size: 16px;
  font-weight: bold;
  border: none;
  cursor: pointer;
}

.scan-btn:active {
  transform: translateY(2px);
  box-shadow: 0 3px 10px rgba(102, 126, 234, 0.3);
}
</style>
