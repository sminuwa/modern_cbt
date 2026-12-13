import { createApp } from 'vue'
import 'select2/dist/css/select2.min.css'
import './style.css'
import './public-site.css'
import './select2-theme.css'
import './datetime-picker.css'
import App from './App.vue'
import select2Directive from './directives/select2'

const app = createApp(App)
app.directive('select2', select2Directive)
app.mount('#app')
