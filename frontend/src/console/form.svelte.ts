import { tick } from 'svelte';
import { ApiError, type FieldProblems } from '../shared/api';

/** What happens to a form that is sent: it waits, it went well, or the owner reads what is wrong. */
export class Form {
  element = $state<HTMLFormElement>();
  sending = $state(false);
  problems = $state<FieldProblems>({});
  /** Why it did not work, when it is not about a field. */
  failure = $state('');

  /**
   * Sends one request at a time. After a success `done` runs. Otherwise the focus goes to the first
   * field that is wrong. `done` decides whether the form can be sent again.
   */
  async send(request: () => Promise<void>, done: () => void): Promise<void> {
    if (this.sending) return;
    const control = document.activeElement;
    this.sending = true;
    this.failure = '';
    this.problems = {};
    try {
      await request();
      done();
    } catch (error) {
      this.sending = false;
      if (error instanceof ApiError) this.problems = error.fields;
      if (Object.keys(this.problems).length === 0) this.failure = reason(error);
      await tick();
      const field = this.element?.querySelector<HTMLElement>('[aria-invalid="true"]') ?? control;
      if (field instanceof HTMLElement) field.focus();
    }
  }
}

function reason(error: unknown): string {
  switch (error instanceof ApiError && error.status) {
    case 401:
      return 'You are logged out. Log in from another window, then try again here.';
    case 404:
      return 'This link was removed in another window.';
    default:
      return 'That did not work. Try again in a moment.';
  }
}
