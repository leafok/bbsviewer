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
  NSpace,
} from "naive-ui";
import { api } from "../api";
import { useAppStore } from "../stores/app";

const props = defineProps<{ show: boolean }>();
const emit = defineEmits<{ (e: "update:show", value: boolean): void }>();

const store = useAppStore();

const title = ref("");
const content = ref("");
const transship = ref(false);
const replyNote = ref(true);
const busy = ref(false);
const error = ref("");

const isReply = computed(() => store.composeContext.mode === "reply");

watch(
  () => props.show,
  (visible) => {
    if (visible) {
      title.value = store.composeContext.defaultTitle;
      content.value = "";
      transship.value = false;
      replyNote.value = isReply.value;
      error.value = "";
    }
  },
);

async function submit() {
  busy.value = true;
  error.value = "";
  try {
    const ctx = store.composeContext;
    const env = await api.postArticle({
      id: 0,
      replyId: ctx.replyId,
      sid: ctx.sid,
      title: title.value,
      content: content.value,
      transship: !isReply.value && transship.value,
      emoji: 1,
      replyNote: isReply.value ? replyNote.value : false,
      signId: 0,
    });

    const ret = env.return;
    if (ret.code === 0) {
      emit("update:show", false);
      await store.finishPost(ctx.mode, ret.aid || 0, ctx.topicId, ctx.ex);
      return;
    }

    const messages = (ret.errorFields || [])
      .map((field) => field.errMsg)
      .filter((msg) => msg);
    if (ret.message) {
      messages.unshift(ret.message);
    }
    error.value = messages.join("；") || `发表失败 (${ret.code})`;

    for (const field of ret.errorFields || []) {
      const update = (field as { updateValue?: string }).updateValue;
      if (field.id === "title" && typeof update === "string") {
        title.value = update;
      }
      if (field.id === "content" && typeof update === "string") {
        content.value = update;
      }
    }
    if (ret.code === -1 && error.value.includes("登录")) {
      store.loginVisible = true;
    }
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
    :title="isReply ? `回复主题 #${store.composeContext.topicId}` : '发表新文章'"
    style="width: 720px; max-width: 94vw"
    :mask-closable="!busy"
    @update:show="(v: boolean) => emit('update:show', v)"
  >
    <n-form label-placement="top">
      <n-form-item label="标题">
        <n-input v-model:value="title" placeholder="文章标题" maxlength="80" show-count />
      </n-form-item>
      <n-form-item label="正文（支持 LML 标记）">
        <n-input
          v-model:value="content"
          type="textarea"
          placeholder="输入文章内容"
          :autosize="{ minRows: 10, maxRows: 20 }"
        />
      </n-form-item>
      <n-space align="center" style="margin-bottom: 8px">
        <n-checkbox v-if="!isReply" v-model:checked="transship">转载</n-checkbox>
        <n-checkbox v-if="isReply" v-model:checked="replyNote">回复通知</n-checkbox>
        <span class="compose-hint">当前客户端暂不支持上传附件</span>
      </n-space>
      <n-alert v-if="error" type="error" :show-icon="false" style="margin-bottom: 10px">
        {{ error }}
      </n-alert>
      <n-space justify="end">
        <n-button :disabled="busy" @click="emit('update:show', false)">取消</n-button>
        <n-button type="primary" :loading="busy" @click="submit">发表</n-button>
      </n-space>
    </n-form>
  </n-modal>
</template>
