import httpx

from app.accounts.services import brreg
from app.billing.services import reminders, vipps
from app.platform.config import get_settings


def test_patches_a_function_on_its_client(monkeypatch):
    monkeypatch.setattr(brreg, "fetch_company", lambda org_number: {})


def test_patches_the_client_s_transport(monkeypatch):
    monkeypatch.setattr(brreg, "_client", lambda: httpx.AsyncClient())


def test_patches_what_the_client_imported(monkeypatch):
    monkeypatch.setattr(brreg.httpx, "get", lambda url: None)


def test_patches_the_function_where_another_module_imported_it(monkeypatch):
    monkeypatch.setattr(reminders, "create_charge", lambda amount: None)


def test_patches_by_dotted_name(monkeypatch):
    monkeypatch.setattr("app.billing.services.vipps.stop_agreement", lambda agreement_id: None)


def test_patches_a_setting(monkeypatch):
    monkeypatch.setattr(get_settings(), "billing_enabled", True)


def test_patches_a_module_that_calls_no_one(monkeypatch):
    monkeypatch.setattr(reminders, "notice_due", lambda notice, sent_before: True)


def test_calls_the_client(monkeypatch):
    vipps.create_charge(100)


def test_sets_an_attribute_on_something_else(monkeypatch):
    monkeypatch.setattr(httpx, "Client", object)
