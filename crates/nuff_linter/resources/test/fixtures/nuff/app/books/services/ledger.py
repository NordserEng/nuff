from datetime import date


def closing_date(today: date | None = None) -> date:
    return today or date.today()
