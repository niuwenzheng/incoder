<template>
  <div class="test-page">
    <h1>测试页面</h1>
    <p>如果你能看到这个，说明 Vue 正常工作</p>
    <button @click="count++">点击次数: {{ count }}</button>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const count = ref(0)
</script>

<style scoped>
.test-page {
  padding: 20px;
  background: linear-gradient(180deg, #667eea 0%, #764ba2 100%);
  min-height: 100vh;
}

h1 {
  color: white;
  font-size: 24px;
}

p {
  color: white;
  font-size: 16px;
  margin: 10px 0;
}

button {
  padding: 10px 20px;
  font-size: 16px;
  background: white;
  border: none;
  border-radius: 8px;
  cursor: pointer;
}
</style>
