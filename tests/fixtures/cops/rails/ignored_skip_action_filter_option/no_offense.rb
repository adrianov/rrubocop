skip_before_action :login_required, if: :trusted_origin?
skip_before_action :login_required, only: :show
skip_before_action :login_required, except: :admin
