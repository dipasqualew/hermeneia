import hermeneia
from hermeneia.cli import main


def test_package_imports():
    assert hermeneia.__version__


def test_help_prints_usage(capsys):
    assert main(["--help"]) == 0
    assert "usage: hermeneia" in capsys.readouterr().out


def test_no_arguments_is_a_usage_error(capsys):
    assert main([]) == 2
    assert "usage: hermeneia" in capsys.readouterr().err
