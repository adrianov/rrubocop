# frozen_string_literal: true

data.unpack('C*').first
     ^ Style/UnpackFirst: Use `unpack1('C*')` instead of `unpack('C*').first`.
data.unpack('C*')[0]
     ^ Style/UnpackFirst: Use `unpack1('C*')` instead of `unpack('C*')[0]`.
data.unpack('C*').slice(0)
     ^ Style/UnpackFirst: Use `unpack1('C*')` instead of `unpack('C*').slice(0)`.
data.unpack('C*').at(0)
     ^ Style/UnpackFirst: Use `unpack1('C*')` instead of `unpack('C*').at(0)`.
bytes = 'blob'.unpack('h*')[0]
               ^ Style/UnpackFirst: Use `unpack1('h*')` instead of `unpack('h*')[0]`.
