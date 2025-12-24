<template>
    <div>
        <div>
            <QRCode v-if="localIp && httpPort" :value="accessUrl" :size="100" level="M" />
            <p class="qrcode-text">手机端扫码链接</p>
        </div>

        <el-dialog title="网路信息" :model-value="visible" width="100%">
            <el-row :gutter="20" justify="center">
                <!-- 网络信息卡片 -->
                <el-row>
                    <QRCode v-if="localIp && httpPort" :value="accessUrl" :size="400" level="M" />
                </el-row>
                <el-col :xs="24" :sm="20" :md="16" :lg="12">
                    <el-card class="info-card" shadow="hover">
                        <template #header>
                            <div class="card-header">
                                <el-icon>
                                    <Connection />
                                </el-icon>
                                <span>网络信息</span>
                            </div>
                        </template>
                        <div class="info-content">
                            <el-descriptions :column="1" border>
                                <el-descriptions-item label="本地IP地址">
                                    <el-tag type="primary">{{ localIp }}</el-tag>
                                </el-descriptions-item>
                                <el-descriptions-item label="HTTP服务端口">
                                    <el-tag type="success">{{ httpPort }}</el-tag>
                                </el-descriptions-item>
                                <el-descriptions-item label="访问地址">
                                    <el-link :href="accessUrl" target="_blank" type="primary">
                                        http://{{ localIp }}:{{ httpPort }}
                                    </el-link>
                                </el-descriptions-item>
                            </el-descriptions>
                        </div>
                    </el-card>
                </el-col>
            </el-row>

            <template #footer>
                <el-button type="primary" @click="visible = false">关闭</el-button>
            </template>
        </el-dialog>
    </div>

</template>
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { invoke } from "@tauri-apps/api/core";
import QRCode from "qrcode.vue";
import { Connection } from "@element-plus/icons-vue";
const localIp = ref("");
const httpPort = ref("");
const visible = ref(false);

// 计算访问地址
const accessUrl = computed(() => {
    if (localIp.value && httpPort.value) {
        return `http://${localIp.value}:${httpPort.value}`;
    }
    return "";
});

async function fetchLocalIp() {
    try {
        localIp.value = await invoke("get_local_ip");
    } catch (error) {
        console.error("Failed to get local IP:", error);
        localIp.value = "Error getting IP";
    }
}

async function fetchHttpPort() {
    try {
        httpPort.value = await invoke("get_http_port");
    } catch (error) {
        console.error("Failed to get HTTP port:", error);
        httpPort.value = "Error getting port";
    }
}

onMounted(() => {
    fetchLocalIp();
    fetchHttpPort();
});


interface Emits {
    'update:visible': [value: boolean]
    'data-added': []
}

const emit = defineEmits<Emits>()

// 使用emit函数避免未使用变量的警告
// @ts-ignore
function useEmit() {
    return emit;
}
</script>

<style scoped>
.zoom-link {
    color: #007bff;
    text-decoration: underline;
    cursor: pointer;
}
</style>
