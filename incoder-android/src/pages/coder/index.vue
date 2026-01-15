<template>
  <div class="page-container">
    <div class="page-header">
      <button class="back-btn" @click="goBack">←</button>
      <h1 class="page-title">数据录入</h1>
    </div>

    <div class="form-card">
      <div class="form-group">
        <label class="form-label">录入人姓名</label>
        <div class="input-wrapper" :class="{ focused: isInputFocused }">
          <span class="input-icon">👤</span>
          <input
            v-model="name"
            class="form-input"
            @focus="isInputFocused = true"
            @blur="isInputFocused = false"
            placeholder="请输入您的姓名"
          />
        </div>
      </div>

      <button class="scan-button" @click="doScan">
        <div class="scan-button-content">
          <span class="scan-button-icon">📷</span>
          <span class="scan-button-text">开始扫码</span>
        </div>
      </button>

      <div class="tips-section">
        <h3 class="tips-title">操作说明</h3>
        <div class="tips-list">
          <div class="tip-item">
            <span class="tip-number">1</span>
            <span class="tip-text">输入您的姓名</span>
          </div>
          <div class="tip-item">
            <span class="tip-number">2</span>
            <span class="tip-text">点击扫码按钮扫描二维码</span>
          </div>
          <div class="tip-item">
            <span class="tip-number">3</span>
            <span class="tip-text">数据将自动上传至服务器</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useApi } from '../../composables/useApi'

const router = useRouter()
const { apiSendData } = useApi()

const name = ref('')
const isInputFocused = ref(false)
const shouldContinueScan = ref(false)

const goBack = () => {
  router.back()
}

const doScan = async () => {
  if (!name.value.trim()) {
    alert('请先输入您的姓名')
    return
  }

  if (window.__TAURI__) {
    try {
      shouldContinueScan.value = true
      
      while (shouldContinueScan.value) {
        const str = await window.__TAURI__.barcodeScanner.scan()
        const list = str.split(',')
        const code = list[3] || ''
        
        const res = await apiSendData({
          name: name.value,
          code: code,
          data: str
        })
        
        if (res.status === 'success') {
          shouldContinueScan.value = false
          const continueScan = confirm('录入成功，是否继续扫码录入？')
          if (continueScan) {
            shouldContinueScan.value = true
          }
        } else if (res.status === 'duplicate') {
          shouldContinueScan.value = false
          alert('数据重复，该记录已存在，请勿重复录入')
        } else {
          shouldContinueScan.value = false
          alert('录入失败，请检查网络连接后重试')
        }
      }
    } catch (e) {
      console.error('Scan failed:', e)
    }
  } else {
    alert('扫码功能需要在移动设备上使用')
  }
}
</script>

<style scoped>
.page-container {
  padding: 24px;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  background: linear-gradient(180deg, #667eea 0%, #764ba2 100%);
}

.page-header {
  display: flex;
  flex-direction: row;
  align-items: center;
  margin-bottom: 24px;
}

.back-btn {
  background: none;
  border: none;
  font-size: 24px;
  color: #ffffff;
  cursor: pointer;
  padding: 8px;
  margin-right: 12px;
}

.page-title {
  font-size: 28px;
  font-weight: bold;
  color: #ffffff;
  text-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
}

.form-card {
  background-color: #ffffff;
  border-radius: 20px;
  padding: 28px 24px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.12);
}

.form-group {
  margin-bottom: 24px;
}

.form-label {
  font-size: 14px;
  font-weight: 600;
  color: #333333;
  margin-bottom: 10px;
  display: block;
}

.input-wrapper {
  display: flex;
  flex-direction: row;
  align-items: center;
  background-color: #f8f9fa;
  border: 2px solid #e9ecef;
  border-radius: 12px;
  padding: 4px 16px;
  transition: all 0.3s ease;
}

.input-wrapper.focused {
  border-color: #667eea;
  background-color: #ffffff;
  box-shadow: 0 0 0 4px rgba(102, 126, 234, 0.1);
}

.input-icon {
  font-size: 20px;
  margin-right: 12px;
}

.form-input {
  flex: 1;
  font-size: 16px;
  color: #333333;
  padding: 12px 0;
  background-color: transparent;
  border: none;
  outline: none;
}

.form-input::placeholder {
  color: #adb5bd;
}

.scan-button {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border: none;
  border-radius: 14px;
  padding: 0;
  margin-top: 8px;
  box-shadow: 0 6px 20px rgba(102, 126, 234, 0.4);
  transition: all 0.3s ease;
  width: 100%;
  cursor: pointer;
}

.scan-button:active {
  transform: translateY(2px);
  box-shadow: 0 3px 10px rgba(102, 126, 234, 0.3);
}

.scan-button-content {
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: center;
  padding: 18px 32px;
}

.scan-button-icon {
  font-size: 24px;
  margin-right: 10px;
}

.scan-button-text {
  font-size: 18px;
  font-weight: 600;
  color: #ffffff;
}

.tips-section {
  margin-top: 32px;
  padding-top: 24px;
  border-top: 1px solid #f0f0f0;
}

.tips-title {
  font-size: 14px;
  font-weight: 600;
  color: #666666;
  margin-bottom: 16px;
}

.tips-list {
  display: flex;
  flex-direction: column;
}

.tip-item {
  display: flex;
  flex-direction: row;
  align-items: center;
  margin-bottom: 12px;
}

.tip-number {
  width: 24px;
  height: 24px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 12px;
  color: #ffffff;
  font-size: 12px;
  font-weight: bold;
  text-align: center;
  line-height: 24px;
  margin-right: 12px;
}

.tip-text {
  font-size: 14px;
  color: #666666;
}
</style>
