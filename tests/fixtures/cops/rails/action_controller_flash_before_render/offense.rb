# rrubocop-filename: app/controllers/home_controller.rb
class HomeController < ApplicationController
  def create
    flash[:alert] = "msg"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    render :index
  end

  def multi
    flash[:alert] = "a"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    flash[:notice] = "b"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    render :index
  end

  def in_branch
    if valid?
      flash[:alert] = "msg"
      ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    else
      flash[:notice] = "msg"
      ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    end
    render :index
  end

  def trailing
    flash[:alert] = "msg"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
  end

  def via_block
    with_layout do
      flash[:alert] = "msg"
      ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
      render :index
    end
  end
end

class Widget::BaseController < ActionController::Base
  def create
    flash[:alert] = "nope"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    render :index
  end
end

class DerivedController < ::ApplicationController
  def create
    flash[:alert] = "m"
    ^^^^^ Rails/ActionControllerFlashBeforeRender: Use `flash.now` before `render`.
    render :index
  end
end
