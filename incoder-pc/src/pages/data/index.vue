<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Refresh,
  Clock,
  FolderOpened,
  Download,
  Delete
} from "@element-plus/icons-vue";
import AddData from './components/addData.vue';
import HttpInfo from "../../components/httpInfo.vue";
import { listen } from '@tauri-apps/api/event';

interface CodeData {
  name: string;
  code: string;
  data: string;
  createTime: number;
  updateTime: number;
}

listen<CodeData>('add-new-data', (event) => {
  console.log(
    `添加数据: ${event.payload.name}, ${event.payload.code}, ${event.payload.data}`
  );
  // 刷新数据列表
  loadAllData();
});

// 查询表单数据
const queryForm = ref({
  name: '',
  code: ''
});

// 数据列表
const dataList = ref<CodeData[]>([]);
const queryResult = ref<CodeData | null>(null);

// 加载状态
const isQueryLoading = ref(false);
const isListLoading = ref(false);

// 消息状态
const message = ref('');
const messageType = ref<'success' | 'error'>('success');

// Excel文件选择相关变量
const selectedFile = ref<File | null>(null);
const selectedFilePath = ref('');

// 导出Excel相关变量
const isExporting = ref(false);

// 删除相关变量
const isDeleting = ref(false);

// 添加数据对话框控制
const showAddDialog = ref(false);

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

// 根据name和code查询数据
// @ts-ignore
async function queryData() {
  if (!queryForm.value.name.trim() || !queryForm.value.code.trim()) {
    showMessage('请填写查询的name和code', 'error');
    return;
  }

  isQueryLoading.value = true;
  queryResult.value = null;

  try {
    const result = await invoke<[string, string, string, number, number] | null>('get_code_data', {
      name: queryForm.value.name.trim(),
      code: queryForm.value.code.trim()
    });

    if (result) {
      queryResult.value = {
        name: result[0],
        code: result[1],
        data: result[2],
        createTime: result[3],
        updateTime: result[4]
      };
      showMessage('查询成功');
    } else {
      showMessage('未找到匹配的数据', 'error');
    }
  } catch (error) {
    console.error('查询数据失败:', error);
    showMessage(`查询数据失败: ${error}`, 'error');
  } finally {
    isQueryLoading.value = false;
  }
}

// 获取所有数据
async function loadAllData() {
  isListLoading.value = true;
  try {
    const results = await invoke<[string, string, string, number, number][]>('get_all_code_data');
    dataList.value = results.map(item => ({
      name: item[0],
      code: item[1],
      data: item[2],
      createTime: item[3],
      updateTime: item[4]
    }));
  } catch (error) {
    console.error('获取数据列表失败:', error);
    showMessage(`获取数据列表失败: ${error}`, 'error');
  } finally {
    isListLoading.value = false;
  }
}

// 删除数据
async function deleteData(row: CodeData) {
  // 确认对话框
  const confirmed = confirm(`确定要删除 "${row.name} - ${row.code}" 这条数据吗？此操作不可撤销。`);
  
  if (!confirmed) {
    return;
  }

  isDeleting.value = true;
  try {
    await invoke('delete_code_data', {
      name: row.name,
      code: row.code
    });
    showMessage('数据删除成功');
    // 刷新数据列表
    await loadAllData();
    // 如果查询结果中也有这条数据，清空查询结果
    if (queryResult.value && 
        queryResult.value.name === row.name && 
        queryResult.value.code === row.code) {
      queryResult.value = null;
    }
  } catch (error) {
    console.error('删除数据失败:', error);
    showMessage(`删除数据失败: ${error}`, 'error');
  } finally {
    isDeleting.value = false;
  }
}

// 清除所有数据
async function clearAllData() {
  // 双重确认对话框
  const firstConfirm = confirm('确定要清除所有数据吗？此操作将删除数据库中的所有记录。');
  
  if (!firstConfirm) {
    return;
  }
  
  const secondConfirm = confirm('⚠️ 危险操作 ⚠️\n\n您即将删除所有数据，此操作不可撤销！\n\n请再次确认您要清除所有数据。');
  
  if (!secondConfirm) {
    return;
  }

  isDeleting.value = true;
  try {
    await invoke('clear_all_data');
    showMessage('所有数据清除成功');
    // 清空数据列表
    dataList.value = [];
    // 清空查询结果
    queryResult.value = null;
  } catch (error) {
    console.error('清除数据失败:', error);
    showMessage(`清除数据失败: ${error}`, 'error');
  } finally {
    isDeleting.value = false;
  }
}

// 格式化时间
function formatTime(timestamp: number): string {
  return new Date(timestamp * 1000).toLocaleString('zh-CN');
}

// 设置Excel文件路径
async function setExcelFilePath() {
  try {
    await invoke("set_file_path", { path: selectedFilePath.value });
    showMessage('Excel文件路径已设置', 'success');
  } catch (error) {
    console.error('设置Excel文件路径失败:', error);
    showMessage(`设置Excel文件路径失败: ${error}`, 'error');
  }
}

// 处理文件选择
async function handleFileSelect() {
  try {
    // 使用Tauri的dialog API打开文件选择对话框
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: "Excel Files", extensions: ["xlsx"] },
      ],
    });

    if (selected) {
      // 保存选择的文件路径
      selectedFilePath.value = selected;
      // 调用Rust函数设置Excel文件路径
      await setExcelFilePath();
      // 提取文件名用于显示
      const fileName = selected.split("\\").pop() || selected;
      // 创建一个模拟的File对象用于显示
      selectedFile.value = {
        name: fileName,
        lastModified: Date.now(),
        lastModifiedDate: new Date(),
        size: 0,
        type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        webkitRelativePath: ""
      } as unknown as File;
    }
  } catch (error) {
    console.error('选择文件失败:', error);
    showMessage(`选择文件失败: ${error}`, 'error');
  }
}

// 导出Excel文件
async function exportToExcel() {
  isExporting.value = true;

  try {
    // 生成带时间戳的文件名
    const now = new Date();
    const year = now.getFullYear();
    const month = String(now.getMonth() + 1).padStart(2, '0');
    const day = String(now.getDate()).padStart(2, '0');
    const hour = String(now.getHours()).padStart(2, '0');
    const minute = String(now.getMinutes()).padStart(2, '0');
    const second = String(now.getSeconds()).padStart(2, '0');
    const fileName = `数据导出_${year}${month}${day}_${hour}${minute}${second}.xlsx`;

    // 使用Tauri的dialog API打开文件夹选择对话框
    const selectedFolder = await open({
      multiple: false,
      directory: true,
    });

    if (selectedFolder) {
      // 在选择的文件夹中生成文件路径
      const finalPath = selectedFolder.endsWith('\\') || selectedFolder.endsWith('/')
        ? selectedFolder + fileName
        : selectedFolder + '\\' + fileName;

      // 调用Rust函数导出Excel
      await invoke('export_to_excel', {
        outputPath: finalPath
      });

      showMessage(`Excel文件导出成功：${fileName}`);
    }
  } catch (error) {
    console.error('导出Excel文件失败:', error);
    showMessage(`导出Excel文件失败: ${error}`, 'error');
  } finally {
    isExporting.value = false;
  }
}

// 处理数据添加成功事件
function handleDataAdded() {
  showMessage('数据添加成功');
  // 刷新数据列表
  loadAllData();
}

// 页面加载时获取数据
loadAllData();
</script>

<template>
  <div class="data-page">
    <!-- 消息提示 -->
    <el-alert v-if="message" :title="message" :type="messageType === 'success' ? 'success' : 'error'" :closable="false"
      show-icon style="margin-bottom: 20px;" />

    <div class="add-data-content">
      <el-row>
        <el-col :span="6">
          <HttpInfo />
        </el-col>
        <el-col :span="18">

          <el-button type="primary" :icon="FolderOpened" @click="handleFileSelect" size="large">
            导入Excel数据
          </el-button>

          <el-button type="success" :icon="Download" @click="exportToExcel" :loading="isExporting" size="large"
            style="margin-left: 10px;">
            {{ isExporting ? '正在导出...' : '导出Excel文件' }}
          </el-button>

          <!-- <el-button 
          type="primary" 
          :icon="Plus" 
          @click="showAddDialog = true"
          size="large"
        >
          添加新数据
        </el-button> -->
        </el-col>
      </el-row>
    </div>

    <!-- 数据列表 -->
    <el-card class="list-card" shadow="hover">
      <template #header>
        <div class="card-header">
          <span>所有数据</span>
          <div class="header-actions">
            <el-button 
              :icon="Refresh" 
              @click="loadAllData"
              :loading="isListLoading"
              type="primary"
              plain
            >
              {{ isListLoading ? '正在刷新...' : '刷新列表' }}
            </el-button>
            <el-button 
              :icon="Delete" 
              @click="clearAllData"
              :loading="isDeleting"
              type="danger"
              plain
              :disabled="dataList.length === 0"
            >
              {{ isDeleting ? '正在清除...' : '清除所有数据' }}
            </el-button>
          </div>
        </div>
      </template>

      <el-table :data="dataList" v-loading="isListLoading" element-loading-text="正在加载数据..." stripe border
        style="width: 100%">
        <el-table-column prop="name" label="名称" min-width="120">
          <template #default="{ row }">
            <el-tag type="primary">{{ row.name }}</el-tag>
          </template>
        </el-table-column>

        <el-table-column prop="code" label="代码" min-width="100">
          <template #default="{ row }">
            <el-tag type="success">{{ row.code }}</el-tag>
          </template>
        </el-table-column>

        <el-table-column prop="data" label="数据" min-width="200">
          <template #default="{ row }">
            <el-tooltip :content="row.data" placement="top">
              <el-text truncated style="max-width: 200px;">
                {{ row.data }}
              </el-text>
            </el-tooltip>
          </template>
        </el-table-column>

        <el-table-column prop="createTime" label="创建时间" min-width="150">
          <template #default="{ row }">
            <el-text type="info" size="small">
              <el-icon>
                <Clock />
              </el-icon>
              {{ formatTime(row.createTime) }}
            </el-text>
          </template>
        </el-table-column>

        <el-table-column prop="updateTime" label="更新时间" min-width="150">
          <template #default="{ row }">
            <el-text type="info" size="small">
              <el-icon>
                <Clock />
              </el-icon>
              {{ formatTime(row.updateTime) }}
            </el-text>
          </template>
        </el-table-column>

        <el-table-column label="操作" min-width="120" fixed="right">
          <template #default="{ row }">
            <el-button type="danger" size="small" @click="deleteData(row)" :loading="isDeleting">
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>

      <el-empty v-if="dataList.length === 0 && !isListLoading" description="暂无数据" :image-size="100" />
    </el-card>

    <!-- 添加数据对话框组件 -->
    <AddData v-model:visible="showAddDialog" @data-added="handleDataAdded" />
  </div>
</template>

<style scoped>
.data-page {
  max-width: 1400px;
  margin: 0 auto;
  padding: 20px;
  background-color: #f6f6f6;
  min-height: calc(100vh - 60px);
}

/* 卡片样式 */
.form-card,
.list-card,
.excel-card {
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

.header-actions {
  display: flex;
  gap: 8px;
  margin-left: auto;
}

/* 表单样式 */
.el-form {
  padding: 10px 0;
}

.el-form-item {
  margin-bottom: 20px;
}

/* 查询结果样式 */
.query-result {
  margin-top: 20px;
}

.el-descriptions {
  margin-top: 15px;
}

/* 表格样式 */
.el-table {
  border-radius: 8px;
  overflow: hidden;
}

.el-table .el-tag {
  margin-right: 5px;
}

/* 空状态样式 */
.el-empty {
  padding: 40px 0;
}

/* Excel功能区域样式 */
.excel-content {
  padding: 10px 0;
}

.file-selector {
  margin-bottom: 20px;
}

.file-info {
  margin-top: 15px;
}

.file-path {
  margin-top: 10px;
}

.path-text {
  background-color: #f5f5f5;
  padding: 8px 12px;
  border-radius: 6px;
  font-size: 0.9rem;
  color: #666;
  display: block;
}

/* 添加数据按钮样式 */
.add-data-card {
  margin-bottom: 20px;
  border-radius: 12px;
}

.add-data-content {
  padding: 20px 0;
  text-align: center;
}

/* 页面头部样式 */
:deep(.el-page-header) {
  background-color: #ffffff;
  padding: 20px;
  border-radius: 12px;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
  margin-bottom: 20px;
}

/* 响应式设计 */
@media (max-width: 1200px) {
  .data-page {
    padding: 15px;
  }
}

@media (max-width: 768px) {
  .data-page {
    padding: 10px;
  }

  .el-row {
    margin: 0 !important;
  }

  .el-col {
    margin-bottom: 20px;
  }

  .card-header {
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
  }
  
  .header-actions {
    width: 100%;
    justify-content: flex-start;
  }
  
  .el-form-item {
    margin-bottom: 15px;
  }
  
  .el-button--large {
    width: 100%;
  }
}

@media (max-width: 480px) {
  .data-page {
    padding: 5px;
  }

  .form-card,
  .list-card {
    margin-bottom: 15px;
  }

  :deep(.el-page-header) {
    padding: 15px;
    margin-bottom: 15px;
  }
}

/* 深色模式适配 */
@media (prefers-color-scheme: dark) {
  .data-page {
    background-color: #2f2f2f;
    color: #f6f6f6;
  }

  .form-card,
  .list-card {
    background-color: #3a3a3a;
    border-color: #555;
  }

  .add-data-card {
    background-color: #3a3a3a;
    border-color: #555;
  }
  
  .header-actions {
    background-color: transparent;
  }

  .card-header {
    color: #ffffff;
  }

  :deep(.el-page-header) {
    background-color: #3a3a3a;
    color: #ffffff;
  }

  :deep(.el-descriptions) {
    background-color: #3a3a3a;
    border-color: #555;
  }

  :deep(.el-descriptions__label) {
    background-color: #4a4a4a;
    color: #ffffff;
  }

  :deep(.el-descriptions__content) {
    background-color: #3a3a3a;
    color: #ffffff;
  }

  :deep(.el-table) {
    background-color: #3a3a3a;
    border-color: #555;
  }

  :deep(.el-table th) {
    background-color: #4a4a4a;
    color: #ffffff;
  }

  :deep(.el-table td) {
    background-color: #3a3a3a;
    color: #ffffff;
  }

  :deep(.el-input__wrapper) {
    background-color: #4a4a4a;
    border-color: #555;
  }

  :deep(.el-input__inner) {
    color: #ffffff;
  }

  :deep(.el-textarea__inner) {
    background-color: #4a4a4a;
    border-color: #555;
    color: #ffffff;
  }
}
</style>