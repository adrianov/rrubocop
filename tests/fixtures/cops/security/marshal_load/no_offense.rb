data = Marshal.dump("{}")

data = Marshal.load(Marshal.dump({}))

data = ::Marshal.restore(::Marshal.dump(obj))

loaded = JSON.load(json)

data = Marshal.unload(blob)

klass = Marshal

data = klass.load(raw)

def load; end
