// vp check's type checker can't read .vue files; vue-tsc still uses their real types.
declare module '*.vue' {
    import type { DefineComponent } from 'vue';
    const component: DefineComponent;
    export default component;
}
