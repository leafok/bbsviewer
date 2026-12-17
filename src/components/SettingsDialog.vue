<script setup lang="ts">
import { reactive, ref, watch } from "vue";
import {
  NAlert,
  NButton,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSpace,
  NSwitch,
} from "naive-ui";
import type { Settings } from "../api";
import { useAppStore } from "../stores/app";

const props = defineProps<{ show: boolean }>();
const emit = defineEmits<{ (e: "update:show", value: boolean): void }>();

const store = useAppStore();
const form = reactive<Settings>({ ...store.settings });
const busy = ref(false);
const error = ref("");

watch(
  () => props.show,
  (visible) => {
    if (visible) {
      Object.assign(form, store.settings);
      error.value = "";
    }
  },
);

async function save() {
  busy.value = true;
  error.value = "";
  try {
    await store.saveSettingsAction({ ...form });
    emit("update:show", false);
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <n-modal
    :show="props.show"
    preset="card"
    title="设置"
    style="width: 520px; max-width: 92vw"
    @update:show="(v: boolean) => emit('update:show', v)"
  >
    <n-form label-placement="left" :label-width="96">
      <n-form-item label="站点地址">
        <n-input v-model:value="form.base_url" placeholder="https://www.fenglin.info/bbs" />
      </n-form-item>
      <n-form-item label="HTTP 代理">
        <n-switch v-model:value="form.proxy_enabled" />
      </n-form-item>
      <template v-if="form.proxy_enabled">
        <n-form-item label="代理服务器">
          <n-input v-model:value="form.proxy_server" placeholder="127.0.0.1" />
        </n-form-item>
        <n-form-item label="端口">
          <n-input v-model:value="form.proxy_port" placeholder="7890" />
        </n-form-item>
        <n-form-item label="用户名">
          <n-input v-model:value="form.proxy_username" placeholder="可选" />
        </n-form-item>
        <n-form-item label="密码">
          <n-input
            v-model:value="form.proxy_password"
            type="password"
            show-password-on="click"
            placeholder="可选"
          />
        </n-form-item>
      </template>
      <n-alert v-if="error" type="error" :show-icon="false">{{ error }}</n-alert>
      <n-space justify="end" style="margin-top: 8px">
        <n-button :disabled="busy" @click="emit('update:show', false)">取消</n-button>
        <n-button type="primary" :loading="busy" @click="save">保存</n-button>
      </n-space>
    </n-form>
  </n-modal>
</template>
