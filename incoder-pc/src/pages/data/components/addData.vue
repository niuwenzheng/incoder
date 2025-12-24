<template>
    <el-dialog 
        title="添加数据" 
        :model-value="visible" 
        @update:model-value="$emit('update:visible', $event)"
        width="30%"
    >
        <!-- 插入/更新数据表单 -->
        <el-card class="form-card" shadow="hover">
            <template #header>
                <div class="card-header">
                    <el-icon>
                        <Plus />
                    </el-icon>
                    <span>插入/更新数据</span>
                </div>
            </template>

            <el-form :model="formData" label-width="80px" @submit.prevent="insertData" v-loading="isLoading"
                element-loading-text="正在插入数据...">
                <el-form-item label="名称" prop="name">
                    <el-input v-model="formData.name" placeholder="请输入名称" :prefix-icon="Document" clearable />
                </el-form-item>

                <el-form-item label="代码" prop="code">
                    <el-input v-model="formData.code" placeholder="请输入代码" :prefix-icon="Edit" clearable />
                </el-form-item>

                <el-form-item label="数据" prop="data">
                    <el-input v-model="formData.data" type="textarea" placeholder="请输入数据内容" :rows="4" resize="vertical"
                        clearable />
                </el-form-item>

                <el-form-item>
                    <el-button type="primary" :icon="Plus" @click="insertData" :loading="isLoading" size="large">
                        {{ isLoading ? '正在插入...' : '插入/更新数据' }}
                    </el-button>
                </el-form-item>
            </el-form>
        </el-card>
    </el-dialog>
</template>
<script setup lang="ts">
import { ref, watch } from 'vue'
import { 
  Plus, 
  Edit,
  Document} from "@element-plus/icons-vue";
import { invoke } from "@tauri-apps/api/core";

interface Props {
  visible: boolean
}

interface Emits {
  'update:visible': [value: boolean]
  'data-added': []
}

const props = defineProps<Props>()
const emit = defineEmits<Emits>()

const isLoading = ref(false);
// 消息状态
const message = ref('');
const messageType = ref<'success' | 'error'>('success');

// 表单数据
const formData = ref({
  name: '',
  code: '',
  data: ''
});

// 清空消息
function clearMessage() {
  setTimeout(() => {
    message.value = '';
  }, 3000);
}

// 显示消息
function showMessage(msg: string, type: 'success' | 'error' = 'success') {
  message.value = msg;
  messageType.value = type;
  clearMessage();
}


// 插入或更新数据
async function insertData() {
  if (!props.visible) return
  
  if (!formData.value.name.trim() || !formData.value.code.trim() || !formData.value.data.trim()) {
    showMessage('请填写所有字段', 'error');
    return;
  }

  isLoading.value = true;
  try {
    await invoke('insert_code_data', {
      name: formData.value.name.trim(),
      code: formData.value.code.trim(),
      data: formData.value.data.trim()
    });
    showMessage('数据插入/更新成功');
    // 清空表单
    formData.value = { name: '', code: '', data: '' };
    // 发送数据添加成功事件
    emit('data-added');
    // 关闭对话框
    emit('update:visible', false);
  } catch (error) {
    console.error('插入数据失败:', error);
    showMessage(`插入数据失败: ${error}`, 'error');
  } finally {
    isLoading.value = false;
  }
}

// 监听对话框状态变化，当关闭时重置表单
watch(() => props.visible, (newVisible) => {
  if (!newVisible) {
    formData.value = { name: '', code: '', data: '' };
  }
});
</script>
