import { ref } from 'vue'
	import { setServerHost, getServerHost } from '../common/index.uts'

	
const __sfc__ = defineComponent({
  __name: 'server',
  setup(__props) {
const __ins = getCurrentInstance()!;
const _ctx = __ins.proxy as InstanceType<typeof __sfc__>;
const _cache = __ins.renderCache;

	const serverHost = ref('')

	// 定义扫码方法
	function scan() {
		uni.scanCode({
			success: (res : ScanCodeSuccess) => {
				console.log('res: ', res, " at components/server.uvue:28");
				serverHost.value = res.result
				setServerHost(serverHost.value)
			},
			fail: (err : ScanCodeFail) => {
				console.log('err: ', err, " at components/server.uvue:33");
			}
		});
	}

	async function init() {
		serverHost.value = await getServerHost();
	}
	init()

return (): any | null => {

const _component_p = resolveComponent("p")

  return _cE("view", null, [
    _cE("view", null, [
      _cE("view", null, [
        _cV(_component_p, null, _uM({
          default: withSlotCtx((): any[] => [_tD(serverHost.value)]),
          _: 1 /* STABLE */
        })),
        isTrue(serverHost.value)
          ? _cE("button", _uM({
              key: 0,
              onClick: scan
            }), "重置")
          : _cC("v-if", true)
      ])
    ]),
    serverHost.value === '' 
      ? _cE("view", _uM({
          key: 0,
          class: "uni-padding-wrap uni-common-mt"
        }), [
          _cE("view", _uM({ class: "uni-btn-v" }), [
            _cE("button", _uM({
              type: "primary",
              onClick: scan
            }), "扫桌面软件二维码")
          ])
        ])
      : _cC("v-if", true)
  ])
}
}

})
export default __sfc__
const GenComponentsServerStyles = [_uM([["scan-result", _pS(_uM([["minHeight", 25], ["lineHeight", "25px"]]))]])]
