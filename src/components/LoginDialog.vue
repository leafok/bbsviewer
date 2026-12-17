<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  NAlert,
  NButton,
  NCheckbox,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSpin,
  NSpace,
} from "naive-ui";
import type { LoginParams } from "../api";
import { api } from "../api";
import { useAppStore } from "../stores/app";

const props = defineProps<{ show: boolean }>();
const emit = defineEmits<{ (e: "update:show", value: boolean): void }>();

const store = useAppStore();

const username = ref("");
const password = ref("");
const passwordNew = ref("");
const vnStr = ref("");
const captcha = ref("");
const agreement = ref(false);

const busy = ref(false);
const error = ref("");
const showMfa = ref(false);
const showNewPass = ref(false);
const showAgreement = ref(false);
const agreementHtml = ref("");

watch(
  () => props.show,
  (visible) => {
    if (visible) {
      error.value = "";
      password.value = "";
      passwordNew.value = "";
      vnStr.value = "";
      captcha.value = "";
      agreement.value = false;
      showMfa.value = false;
      showNewPass.value = false;
      showAgreement.value = false;
      agreementHtml.value = "";
    }
  },
);

async function loadCaptcha() {
  try {
    captcha.value = await api.fetchCaptcha();
  } catch (e) {
    error.value = String(e);
  }
}

async function submit() {
  busy.value = true;
  error.value = "";
  try {
    const params: LoginParams = {
      username: username.value.trim(),
      password: password.value.trim(),
    };
    if (showNewPass.value) {
      params.chPasswd = true;
      params.passwordNew = passwordNew.value.trim();
    }
    if (showMfa.value) {
      params.mfa = true;
      params.vnStr = vnStr.value.trim();
    }
    if (showAgreement.value) {
      params.agreement = agreement.value;
    }

    const env = await store.loginAction(params);
    const code = env.return?.code ?? -1;
    const message = env.return?.message ?? "";

    if (code === 0) {
      emit("update:show", false);
      store.status = "登录成功";
      await store.loadTree();
      return;
    }
    if (code === 1) {
      showMfa.value = true;
      error.value = message || "请输入验证码";
      await loadCaptcha();
      return;
    }
    if (code === 2) {
      showNewPass.value = true;
      error.value = message || "使用临时密码登录需设置新密码";
      return;
    }
    if (code === 4) {
      showAgreement.value = true;
      agreementHtml.value = message;
      error.value = "请阅读并同意用户协议";
      return;
    }
    if (code === 5) {
      showNewPass.value = false;
      passwordNew.value = "";
      error.value = message || "密码已修改，请重新登陆";
      return;
    }
    error.value = message || `登录失败 (${code})`;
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
    title="登录论坛"
    style="width: 420px; max-width: 92vw"
    :mask-closable="!busy"
    @update:show="(v: boolean) => emit('update:show', v)"
  >
    <n-form label-placement="left" :label-width="72">
      <n-form-item label="用户名">
        <n-input v-model:value="username" placeholder="用户名" @keyup.enter="submit" />
      </n-form-item>
      <n-form-item label="密码">
        <n-input
          v-model:value="password"
          type="password"
          show-password-on="click"
          placeholder="密码"
          @keyup.enter="submit"
        />
      </n-form-item>
      <n-form-item v-if="showNewPass" label="新密码">
        <n-input
          v-model:value="passwordNew"
          type="password"
          show-password-on="click"
          placeholder="6-12 位字母数字"
          @keyup.enter="submit"
        />
      </n-form-item>
      <n-form-item v-if="showMfa" label="验证码">
        <n-space align="center">
          <n-input v-model:value="vnStr" placeholder="4 位字符" style="width: 120px" @keyup.enter="submit" />
          <img
            v-if="captcha"
            :src="captcha"
            alt="验证码"
            class="captcha"
            title="点击刷新"
            @click="loadCaptcha"
          />
        </n-space>
      </n-form-item>
      <div v-if="showAgreement" class="agreement-box">
        <div class="agreement-html" v-html="agreementHtml"></div>
        <n-checkbox v-model:checked="agreement">我已阅读并同意上述协议</n-checkbox>
      </div>
      <n-alert v-if="error" type="error" :show-icon="false" style="margin-bottom: 12px">
        {{ error }}
      </n-alert>
      <n-space justify="end">
        <n-button :disabled="busy" @click="emit('update:show', false)">取消</n-button>
        <n-button type="primary" :loading="busy" @click="submit">登录</n-button>
      </n-space>
    </n-form>
  </n-modal>
</template>
