null_devices = %w[/dev/null nul]
config = { unix: '/dev/null', windows: 'nul' }
system('cmd', out: 'NUL:')
puts '/dev/null.txt'
