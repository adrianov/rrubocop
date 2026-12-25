# rrubocop-filename: app/controllers/home_controller.rb
class HomeController < ApplicationController
  def redirect_first
    flash[:alert] = "kept"
    redirect_to :index
  end

  def redirect_in_branch
    if valid?
      flash[:alert] = "kept"
      redirect_to :index
    end
    render :index
  end

  def no_render
    flash[:alert] = "kept"
    log_action
  end

  def in_branch_without_render
    if valid?
      flash[:alert] = "kept"
    end
    log_action
  end

  def flash_now
    flash.now[:alert] = "m"
    render :index
  end
end

class PlainService
  def create
    flash[:alert] = "kept"
    render :index
  end
end

class OtherBaseController < FooController
  def create
    flash[:alert] = "kept"
    render :index
  end
end
