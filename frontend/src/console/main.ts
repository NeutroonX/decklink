import { mount } from 'svelte';
import type { ArrangeData, EditorData } from '../shared/types';
import Arrange from './Arrange.svelte';
import Editor from './Editor.svelte';

const target = document.getElementById('console');
const data = document.getElementById('console-data')?.textContent;

if (target && data) {
  if (target.dataset.screen === 'editor') {
    const props: EditorData = JSON.parse(data);
    mount(Editor, { target, props });
  } else {
    const props: ArrangeData = JSON.parse(data);
    mount(Arrange, { target, props });
  }
}
