IO.select([io], [], [], timeout)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/IncompatibleIoSelectWithFiberScheduler: Use `io.wait_readable(timeout)` instead of `IO.select([io], [], [], timeout)`.
IO.select([], [io])
^^^^^^^^^^^^^^^^^^^ Lint/IncompatibleIoSelectWithFiberScheduler: Use `io.wait_writable` instead of `IO.select([], [io])`.
IO.select([sock])
^^^^^^^^^^^^^^^^^ Lint/IncompatibleIoSelectWithFiberScheduler: Use `sock.wait_readable` instead of `IO.select([sock])`.
::IO.select([io], [])
^^^^^^^^^^^^^^^^^^^^^ Lint/IncompatibleIoSelectWithFiberScheduler: Use `io.wait_readable` instead of `::IO.select([io], [])`.
