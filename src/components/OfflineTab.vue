<script setup lang="ts">
import { computed, ref } from "vue";
import { NButton, NSpace } from "naive-ui";
import type { OfflineTab } from "../stores/app";

const props = defineProps<{ tab: OfflineTab }>();

const reloadIndex = ref(0);
const frameSrc = computed(() => props.tab.entryUrl);
const frameKey = computed(() => `${props.tab.sid}-${props.tab.version ?? ""}-${reloadIndex.value}`);
</script>

<template>
  <div class="offline-wrap">
    <div class="offline-top">
      <span class="offline-path">{{ tab.entryPath }}</span>
      <n-space size="small">
        <n-button size="tiny" @click="reloadIndex++">重新载入</n-button>
      </n-space>
    </div>
    <iframe :key="frameKey" class="offline-frame" :src="frameSrc" allow="scripts"></iframe>
  </div>
</template>
