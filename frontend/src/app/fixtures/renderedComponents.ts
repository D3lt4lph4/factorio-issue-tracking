// The components of the page, taken from the page rendered without a browser, so that a test can make one tell the page what the user does.
import { type Component, type ComponentPublicInstance, type App as VueApp, createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import App from "../App.vue";

/** Renders the page as it now is, and returns those of its components that are one of these, able to tell the page what the user does. */
export async function renderedComponents(components: readonly Component[]): Promise<ComponentPublicInstance[]> {
  const foundComponents: ComponentPublicInstance[] = [];
  const page: VueApp = createSSRApp(App);
  page.mixin({
    created(this: ComponentPublicInstance): void {
      if (components.includes(this.$.type as Component)) {
        foundComponents.push(this);
      }
    },
  });
  await renderToString(page);
  return foundComponents;
}
