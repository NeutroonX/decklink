import { mount } from 'svelte';
import type { ArrangeData } from '../shared/types';
import Arrange from './Arrange.svelte';

const target = document.getElementById('console');
const data = document.getElementById('console-data')?.textContent;

if (target?.dataset.screen === 'arrange' && data) {
  const props: ArrangeData = JSON.parse(data);
  mount(Arrange, { target, props });
}
