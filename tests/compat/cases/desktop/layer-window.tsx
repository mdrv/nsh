// A case of the API's test suite (docs/dev/compatibility.md): a window
// anchored to the screen's edges. On Wayland it is a layer surface, a panel
// the compositor places and stretches: `screenAnchor` names the edges,
// `screenMargin` the distance from them, `exclusiveZone` the room the other
// windows leave it, `layerNamespace` the name the compositor's rules select
// it by and `layerKeyboard` when it takes the keyboard; `level="desktop"` is
// the wallpaper's level. Elsewhere the attributes are kept and have no
// effect. The script checks the window opens with them and that the app's
// signal reaches it.
import { signal, Text, View } from 'nsh'
import { Window, windows } from 'nsh/desktop'

function App() {
	const title = signal('Bar')
	return (
		<View style={{ flex: 1, paddingTop: 64 }}>
			<Text>{`Windows: ${windows().map((w) => w.id).join(',')}`}</Text>
			<View testID='rename' onPress={() => title.set('Renamed')}>
				<Text>Rename</Text>
			</View>
			<Window
				id='bar'
				kind='panel'
				screenAnchor='fullBottom'
				screenMargin={{ width: 0, height: 0 }}
				exclusiveZone='auto'
				layerNamespace='panel'
				layerKeyboard='none'
				transparent={true}
			>
				<Text>{title()}</Text>
			</Window>
			<Window id='wall' level='desktop' screenAnchor='all' defaultOpen={false}>
				<Text>Wallpaper</Text>
			</Window>
		</View>
	)
}

export default App
