import Server from "../../components/server.uvue"
	
const __sfc__ = defineComponent({
  __name: 'index',
  setup(__props) {
const __ins = getCurrentInstance()!;
const _ctx = __ins.proxy as InstanceType<typeof __sfc__>;
const _cache = __ins.renderCache;

	const title = ref('Hello')

	function toCoder() {
		uni.navigateTo({
			url: '/pages/coder/index'
		})
	}

return (): any | null => {

  return _cE("view", null, [
    _cV(unref(Server)),
    _cE("button", _uM({ onClick: toCoder }), " 开始录入 ")
  ])
}
}

})
export default __sfc__
const GenPagesIndexIndexStyles = []
